#!/usr/bin/env python3
"""Stämmer features/TODO.md, features/order.json och filerna i features/ överens?

  python3 scripts/orkestrering/listan.py

Körs före varje push till develop, se "Vägen till develop" i docs/orkestrering/README.md. Skriver vad som är fel och slutar
med 1. Bara det som git känner till räknas. Att något är byggt kan den inte se, bara att en rad säger det.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DONE = "features/implemented/"
# Det som ligger i features/ utan att vara en uppgift.
NO_TASK = {"features/AGENTS.md", "features/CLAUDE.md", "features/TODO.md", "features/implemented", "features/ui"}
# Rubrikerna i TODO.md, och om det som står under dem är byggt.
HEADINGS = {"Gör dessa grejer": False, "Vänta med dessa": False, "Inne i develop": True, "Färdiga features": True}


def faults(todo, order, tracked):
    """Vad som är fel, en rad var. `tracked` är alla filer i features/."""
    here = set(tracked) | {"/".join(path.split("/")[:n]) for path in tracked for n in range(2, path.count("/") + 1)}
    found, rows, built = [], {}, None
    for line in todo.splitlines():
        if line.startswith("# "):
            built = next((is_built for name, is_built in HEADINGS.items() if line[2:].startswith(name)), built)
        elif line.startswith("features/"):
            path = line.split()[0].rstrip("/")
            if path in rows:
                found.append(f"TODO.md: {path} står två gånger")
            rows[path] = built
            if not built and "i develop" in line and "Kvar att bygga" not in line:
                found.append(f"TODO.md: {path} är inne i develop men står som obyggd. Flytta raden och specen, "
                             'eller skriv "Kvar att bygga: …"')
    lists = {name: [entry["path"].rstrip("/") for entry in order[name]] for name in ("order", "finished")}
    places = [("TODO.md", path, is_built) for path, is_built in rows.items()]
    places += [("order.json", path, name == "finished") for name, paths in lists.items() for path in paths]
    for where, path, is_built in places:
        if path not in here:
            found.append(f"{where}: {path} finns inte")
        elif path.startswith(DONE) != is_built:
            found.append(f"{where}: {path} står som {'byggd' if is_built else 'obyggd'} men ligger "
                         f"{'inte ' if is_built else ''}i {DONE}")
    for path, is_built in rows.items():
        name = "finished" if is_built else "order"
        if path not in lists[name]:
            found.append(f"order.json: {path} saknas under {name}")
    known = set(rows) | set(lists["order"])
    for path in sorted(here):
        top = re.fullmatch(r"features/[^/]+", path)
        task = path.endswith(".md") or any(other.startswith(path + "/") for other in here)
        if top and task and path not in NO_TASK | known:
            found.append(f"{path} har ingen rad i TODO.md eller order.json")
    return found


def main():
    tracked = subprocess.run(["git", "ls-files", "-z", "features"], cwd=ROOT, check=True, capture_output=True,
                             text=True).stdout.split("\0")
    found = faults((ROOT / "features/TODO.md").read_text(encoding="utf-8"),
                   json.loads((ROOT / "features/order.json").read_text(encoding="utf-8")), [p for p in tracked if p])
    print("\n".join(found) if found else "Listan stämmer.")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
