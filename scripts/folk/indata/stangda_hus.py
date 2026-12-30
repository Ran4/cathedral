"""Vilka hus har inget folk längre, så att dörren förblir stängd?  stangda-hus.py [FÖRE] [NU]   Skriver stangda-hus.tsv bredvid sig.
Orkestratorn 2026-12-30: behåll listan och se efter kvällens bakning om någon av dem går att öppna."""
from vag import ROT, HAR, ARB
import json, sys, os
H=ARB+""; F=sys.argv[1] if len(sys.argv)>1 else H+"/fore/assets/world"; N=sys.argv[2] if len(sys.argv)>2 else ROT+"/assets/world"
rows=[]
for t,name in (("","platt"),("terraces/","klättrande")):
    a,b=(json.load(open(f"{p}/{t}navigation.json")) for p in (F,N)); has=lambda d:{p["home_building"] for p in d["resident_places"]["patches"]}-{None}
    for h in sorted(has(a)-has(b)):
        S=[s["xz"] for p in a["resident_places"]["patches"] if p["home_building"]==h for s in p["spots"]]; door=next((b["nodes"][q["node"]] for q in b["doors"] if q["building"]==h),None)
        rows.append((name,h,len(S),"%.1f"%(sum(s[0] for s in S)/len(S)),"%.1f"%(sum(s[1] for s in S)/len(S)),door))
was=[l.rstrip("\n").split("\t")[:2] for l in open(H+"/stangda-hus.tsv")][1:] if os.path.exists(H+"/stangda-hus.tsv") else []
now=[list(r[:2]) for r in rows]
if was: print("öppna igen:",[r for r in was if r not in now],"| nya stängda:",[r for r in now if r not in was])
else: open(H+"/stangda-hus.tsv","w").write("stad\thus\tplatser förut\tx\tz\tdörr\n"+"".join("\t".join(map(str,r))+"\n" for r in rows))
for r in rows: print(*r)
