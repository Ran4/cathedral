#!/usr/bin/env python3
"""En kort mätning på Rasmus dator: vad de sex överblivna skuggvyerna kostar, och om något mer skiljer mot 59. `KORPLAN.md` säger när.

    natt.py           bygger det som saknas och mäter sedan fyra varv. Skickas det igen fortsätter det där det slutade

Allt om vakten, bygget och varven är nattens skript för 60 (`../natten-60/natt.py`). Här byts bara byggena, mappen och mätningen.
Allt skrivs under `/home/ran/tmp/cathedralbevy/nattvyer`, inget i huvudmappen. En fil som heter STOPP bredvid det här skriptet stänger det.
"""
import importlib.util
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("natt", HERE.parent / "natten-60/natt.py")
natt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(natt)

natt.HERE = HERE
natt.NIGHT = natt.AREA / "nattvyer"
natt.OUT = natt.NIGHT / "ut"
# `rattad` är develop `88057a07` med rättningen. Raden `utan` i `matning.tsv` är samma program med CATHEDRAL_SPENT_VIEWS=1.
natt.SHA = {"rattad": "f3bed2b6444623aaf731de693c13367b0cb2aa4b", "59": natt.SHA["59"]}
os.environ.setdefault("NATT_SPEL", str(HERE.parents[1] / "integr/mallar/spel.sh"))


def both():
    """Bygget av 59 tas från dess egen natt om det är kvar."""
    watch, done = natt.Watch(disk=45), natt.NIGHT / "bygget-slut"
    natt.borrow("59")
    for number in natt.SHA:
        natt.finish(watch, number)
    done.touch()


def main():
    if natt.SERVICE not in Path("/proc/self/cgroup").read_text() and "NATT_PROV" not in os.environ:
        raise SystemExit(f"det här körs bara i {natt.SERVICE}")
    natt.OUT.mkdir(parents=True, exist_ok=True)
    try:
        both()
        code = natt.timing("matning.tsv", 4, "fart")
        code = natt.BUSY if natt.LEFT_OUT else code
    except (natt.Stop, natt.Dark) as why:
        natt.say("SLUTAR:", why)
        code = natt.BUSY
    natt.say("HANN INTE: " + "; ".join(natt.LEFT_OUT) if natt.LEFT_OUT else "", f"NATTVYER kod={code}")
    return code


if __name__ == "__main__":
    sys.exit(main())
