"""Skapa CATHEDRAL_DRIVE eller jämför privata baslinjer. Kör aldrig spelet här."""
import argparse
import csv
import gzip
import json
import math
import re
import sys
from hashlib import sha256
from pathlib import Path

WORK_ROOT = Path("/home/ran/tmp/cathedralbevy")

SERIES = {
    "day01": ("dayspring", "clear"),
    "noon01": ("highwick", "clear"),
    "night01": ("snuffing", "rain 0.45"),
    "narrow01": ("highwick", "clear"),
    "dusk01": ("lamplight", "rain 0.45"),
    "focus01": ("highwick", "clear"),
    "street01": ("dayspring", "clear"),
    "survey01": ("dayspring", "clear"),  # Endast separat externt register
}
WARM = ("sleep-sim 8; wait-online; weather {}; tp 2 0.91 129 0 14; key Quote; "
        "sleep-sim 4; shot warmup0; tp 8 0.91 94 180 1; key Quote; sleep-sim 5; "
        "shot warmup1; sleep-sim 3")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def table(file):
    with file.open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def register(args):
    chosen = {}
    seen = set()
    for r in table(args.register):
        name = r["id"]
        require(re.fullmatch(r"[A-Z]\d\d", name) and name not in seen, f"Fel id {name}")
        seen.add(name)
        require(r["serie"] in SERIES and r["lage"] in ("mark", "flyg")
                and r["spara"] in ("0", "1"), name)
        if r["serie"] != args.serie or (args.id and name not in args.id):
            continue
        coords = [r[k] for k in ("x", "kropp_y", "z", "yaw", "pitch")]
        require(all(re.fullmatch(r"-?\d+(\.\d+)?", s) for s in coords), name)
        cmd = ["tp " + " ".join(coords)]
        if r["lage"] == "mark":
            cmd.append("key Quote")
        cmd.extend(["sleep-sim 1.2", "shot " + name])
        if r["spara"] == "1":
            cmd.append("save " + name)
        if r["steg_s"] != "-":
            require(r["lage"] == "mark" and r["spara"] == "1", name)
            for i, t in enumerate(r["steg_s"].split(","), 1):
                require(re.fullmatch(r"-?\d+(\.\d+)?", t) and 0 < abs(float(t)) <= 30, name)
                key = "KeyS" if t.startswith("-") else "KeyW"
                cmd.extend([f"hold-sim {key} {t.lstrip('-')}", "sleep-sim 0.55",
                            f"shot {name}_{i}", f"save {name}_{i}"])
        chosen[name] = cmd
    require(chosen and (not args.id or len(chosen) == len(args.id) and set(chosen) == set(args.id)),
            "Välj befintliga start-id i en enda serie")
    return chosen


def local(run, file):
    require(run.is_relative_to(WORK_ROOT) and run != WORK_ROOT
            and run.resolve(strict=True) == run and run.is_dir(), f"Ogiltig körkatalog {run}")
    # logs/latest_session får peka på en session i samma körning.
    path = (run / file).resolve(strict=True)
    require(path.is_relative_to(run) and path.is_file(), f"Utanför privat körning {path}")
    return path


def shot(run, name, ext):
    return local(run, f"logs/latest_session/screenshots/{name}.{ext}")


def meta(run, name):
    return json.loads(shot(run, name, "json").read_text())


def commands(rows, weather, like):
    actions = [WARM.format(weather)]
    prev = "warmup1"
    for name, group in rows.items():
        if like:
            delta = meta(like, name)["virtual_seconds"] - meta(like, prev)["virtual_seconds"]
            require(delta > 0, f"Fel tidsordning vid {name}")
            # Hoppa över andra kameror men behåll ungefär samma speltid.
            gap = delta - (6 if prev == "warmup1" else 3.5)
            if gap > 1:
                actions.append(f"sleep-sim {gap:.2f}")
        actions.extend(group)
        prev = next(s[5:] for s in reversed(group) if s.startswith("shot "))
    return "; ".join(actions + ["sleep-sim 3", "quit"])


def pose(run, name, data):
    with local(run, f"saves/{name}.save").open("rb") as stream:
        stream.readline()
        with gzip.GzipFile(fileobj=stream) as packed:
            saved = json.load(packed)
    cp, host = saved["checkpoint"], saved["host"]
    actors = cp["state"]["world"]["characters"]
    player = actors["player"]["state"]
    require(0 <= cp["now"] - data["virtual_seconds"] <= 3 and len(actors) > 1,
            f"{name} kontrollera spartid och trafik")
    return (*player["position_m"], math.degrees(player["facing_yaw"]),
            math.degrees(host["pitch"]), host["flying"])


def comparable(a, b):
    return (math.dist(a[:3], b[:3]) <= 0.75 and abs(a[1] - b[1]) <= 0.15
            and abs(math.remainder(a[3] - b[3], 360)) < 0.1
            and abs(a[4] - b[4]) < 0.1 and a[5] == b[5])


def action_key(action):
    # Drive återger tp med kortaste talform (t.ex. -5.20 som -5.2).
    if action.startswith("tp "):
        return ("tp", *map(float, action.split()[1:]))
    return action


def scan(run, rows, series, template=False):
    from PIL import Image

    office, weather = SERIES[series]
    rev = local(run, "revision.txt").read_text().strip()
    require(re.fullmatch(r"[a-f0-9]{40}", rev), "Saknar full revision")
    print(f"{run}  {rev}", file=sys.stderr)
    cfg = local(run, "config.ron").read_text()
    require(all(x in cfg for x in (f'start_office: "{office}"', 'tts_backend: "off"',
                                   "fake_backend: true")), "Fel startkonfiguration")
    log = local(run, "game.log").read_text()
    require("chimneys with drifting smoke" in log and "s online\n" in log
            and re.search(r"\b[1-9]\d* enrolled\b", log) and "s quit\n" in log
            and not re.search(r"wait-online timed out|panicked at|wgpu error|"
                              r"failed to (process|compile|load).*shader|"
                              r"shader.*(validation|compilation) error", log, re.I),
            "Ofullständig stad, trafik eller körning")
    events = re.findall(r"^\[drive\] ([\d.]+)s (.+)$", log, re.M)
    acts = [a for _, a in events if a != "online" and not a.startswith("simulation wait ")]
    times = {a[5:]: float(t) for t, a in events if a.startswith("shot ")}
    warmup = WARM.format(weather).split("; ")
    require(acts[:len(warmup)] == warmup, "Fel förvärmning eller väder")
    require(len(times) == sum(a.startswith("shot ") for a in acts), "Upprepat bild-id")
    # Läs även förvärmningen men redovisa den aldrig som underlag.
    seen, report, review = {}, {}, {}
    if not template:
        for entry in table(local(run, "urval.tsv")):
            require(entry["id"] not in review, "Dubbel bedömning")
            review[entry["id"]] = entry
    prev_time = 0
    for name in ["warmup0", "warmup1", *rows]:
        warm = name.startswith("warmup")
        group = ["shot " + name] if warm else rows[name]
        i = acts.index("shot " + name) - group.index("shot " + name)
        require(i >= 0 and list(map(action_key, acts[i:i + len(group)])) == list(map(action_key, group)),
                f"{name} fel kamera eller rörelse")
        prev = None
        for key in (s[5:] for s in group if s.startswith("shot ")):
            path = shot(run, key, "png")
            data = meta(run, key)
            c, w = data["clock"], data["weather"]
            require(abs(times[key] - data["wall_seconds"]) < 0.2
                    and times[key] > prev_time and c["day"] == 2 and c["scale"] == 1
                    and c["seconds_per_day"] == 3600 and 0 <= c["fraction"] < 1
                    and w["kind"] == weather.split()[0]
                    and abs(w["precipitation"] - (0 if weather == "clear" else 0.45)) < 0.001,
                    f"{key} fel tid, takt eller väder")
            prev_time = times[key]
            with Image.open(path) as im:
                require(im.format == "PNG" and im.size == (1920, 1080), f"{key} fel bildformat")
                centre = im.crop((40, 160, 1480, 830)).convert("RGB")
                digest = sha256(centre.tobytes()).hexdigest()
                flat = all(a == b for a, b in centre.getextrema())
            other = seen.setdefault(digest, key)
            if warm:
                continue
            status = []
            if flat or other != key:
                status.append("tom" if flat else "identisk-" + other)
            point = None
            if "save " + key in group:
                point = pose(run, key, data)
                if prev and math.dist(prev[:3], point[:3]) < 0.10:
                    status.append("stopp")
                if not prev and not comparable(point, [*map(float, group[0].split()[1:]),
                                                       "key Quote" not in group]):
                    status.append("avvikande-start")
                prev = point
            file_hash = sha256(path.read_bytes()).hexdigest()
            if template:
                print(key, file_hash, "ogranskad", ",".join(status), sep="\t")
            else:
                mark = review.get(key, {})
                if mark.get("sha256") != file_hash:
                    status.append("saknas-eller-ändrad")
                elif mark.get("status") != "ok":
                    status.append(mark.get("status") or "ogranskad")
            report[key] = (status, c["fraction"] * 86400, w["surface_wetness"], point, digest)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kommando", choices=("plan", "urval", "kontroll"))
    parser.add_argument("serie", choices=SERIES)
    parser.add_argument("run", nargs="?", type=Path)
    parser.add_argument("--register", type=Path, default=Path(__file__).with_name("kameror.tsv"))
    parser.add_argument("--id", nargs="+", help="Start-id med alla gångsteg")
    parser.add_argument("--mot", type=Path, help="Förebilder för tidssättning eller jämförelse")
    args = parser.parse_args()
    rows = register(args)
    if args.kommando == "plan":
        require(not args.run, "Plan skriver till standardutmatning")
        print(commands(rows, SERIES[args.serie][1], args.mot))
        return 0
    require(args.run, "Välj en privat körning")
    if args.kommando == "urval":
        print("id\tsha256\tstatus\tkommentar")
        scan(args.run, rows, args.serie, True)
        return 0
    if args.mot:
        require(local(args.run, "config.ron").read_bytes() == local(args.mot, "config.ron").read_bytes(),
                "Olika konfigurationer")
    after = scan(args.run, rows, args.serie)
    before = scan(args.mot, rows, args.serie) if args.mot else {}
    failed = 0
    print("id\ttid\tresultat\tkropp_xyz\toga_y\tyaw\tpitch\tflyg")
    for key, (flags, t, wet, p, digest) in after.items():
        if before:
            errors, t0, wet0, p0, d0 = before[key]
            flags.extend("före-" + e for e in errors)
            if digest == d0:
                flags.append("identisk-före")
            if abs(t - t0) > 600 or abs(wet - wet0) > 0.10:
                flags.append("ljus-eller-väta")
            if p and not comparable(p, p0):
                flags.append("skild-position")
        xyz = ",".join(f"{n:.3f}" for n in p[:3]) if p else "enbart-kommando"
        extra = (f"{p[1]+0.65:.3f}", f"{p[3]:.2f}", f"{p[4]:.2f}", p[5]) if p else ("-",) * 4
        print(key, f"{int(t)//3600:02}:{int(t)//60%60:02}:{int(t)%60:02}",
              ",".join(dict.fromkeys(flags)) or "ok", xyz, *extra, sep="\t")
        failed += bool(flags)
    return int(bool(failed))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, KeyError, TypeError, OSError, EOFError) as error:
        print(f"Kan inte jämföra. {error}", file=sys.stderr)
        sys.exit(2)
