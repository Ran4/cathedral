"""Vad lyktans skuggkarta kostar när man inte håller i något: samma bygge med och utan CATHEDRAL_LANTERN_SHADOWS=0. Fönster och medianer som las.py.

    python3 -I -B lyktans_skuggkarta.py NATTEN-60 UT
"""
import csv, importlib.util, sys
from pathlib import Path
W, UT = Path(sys.argv[1]), Path(sys.argv[2])
s = importlib.util.spec_from_file_location("las", W / "las.py"); las = importlib.util.module_from_spec(s); s.loader.exec_module(las)
n = las.Night(UT / "lykta")
cams = [r for r in csv.DictReader(open(W / "matkameror.tsv"), delimiter="\t") if r["namn"].startswith("lykta-")]
parts = {"bildrutan": las.total, "väntan på renderaren": lambda w: w["between"].get("wait for the renderer"), "PostUpdate": lambda w: w["stages"].get("PostUpdate"),
         "kort: bin_unpacking": lambda w: w["gpu"]["ms"].get("bin_unpacking"), "kort: early_mesh_preprocessing": lambda w: w["gpu"]["ms"].get("early_mesh_preprocessing")}
print("| Vad | I handen | Ställe | Utan skuggkarta, ms | Som i spelet, ms | Skillnad | ± | Varven |\n|---|---|---|---:|---:|---:|---:|---|")
for what, value in parts.items():
    for hand, text in (("", "inget"), ("lyktan", "lyktan tänd")):
        found = []
        for c in cams:
            at = las.holding(las.spot(c["tp"]), hand)
            if d := n.differ("skuggor", "utan-skuggor", at, value):
                mid, err = las.middle_of(d); found.append(mid)
                print(f"| {what} | {text} | {c['namn']} | {n.level('utan-skuggor', at, value):.2f} | {n.level('skuggor', at, value):.2f} | {mid:+.2f} | {err:.2f} | {' '.join(f'{x:+.2f}' for x in d)} |")
        if found: print(f"| {what} | {text} | **median** | | | **{las.median(found):+.2f}** | | |")
