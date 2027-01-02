"""Hela bildrutan, dess steg och varje pass på grafikkortet, 60 mot 59, plats för plats. Samma fönster och medianer som las.py."""
import importlib.util, sys, csv
from pathlib import Path
W=Path(sys.argv[1]); UT=Path(sys.argv[2]); TO=Path(sys.argv[3])
s=importlib.util.spec_from_file_location("las",W/"las.py"); las=importlib.util.module_from_spec(s); s.loader.exec_module(las)
n=las.Night(UT/"fart")
cams=[r for r in csv.DictReader(open(W/"matkameror.tsv"),delimiter="\t") if r["plan"]=="60"]
wins=[w for bp,_ in n.runs.values() for o in bp.values() for w in o]
stages=sorted({k for w in wins for k in w["stages"]}); between=sorted({k for w in wins for k in w["between"]}); gpu=sorted({k for w in wins for k in w["gpu"]["ms"]}); corners=sorted({k for w in wins for k in w["gpu"]["corners"]})
what=[("bildrutan",las.total)]+[("steg: "+k,lambda w,k=k:w["stages"].get(k)) for k in stages]+[("mellan: "+k,lambda w,k=k:w["between"].get(k)) for k in between]
what+=[("kort: "+k,lambda w,k=k:w["gpu"]["ms"].get(k)) for k in gpu]+[("Mhörn: "+k,lambda w,k=k:(w["gpu"]["corners"].get(k) or 0)/1e6) for k in corners]
with open(TO/"pass-60-mot-59.tsv","w") as f, open(TO/"pass-60-mot-59.md","w") as m:
    print("kamera","vad","ms_59","ms_60","skillnad","fel","varven",sep="\t",file=f)
    print("# Hela bildrutan, dess steg och varje pass, 60 mot 59\n\n"+n.told+" Medianen av varvens medianer i ms, och hörnen i miljoner. Alla tretton ställen, alla pass, i `pass-60-mot-59.tsv`. Här: medianen över ställena, och det som skiljer minst 0,02.\n\n| Vad | 59 | 60 | Skillnad | Minst | Mest |\n|---|---:|---:|---:|---:|---:|",file=m)
    for name,val in what:
        diffs=[];a59=[];a60=[]
        for c in cams:
            at=las.spot(c["tp"]); d=n.differ("60","59",at,val)
            if not d: continue
            mid,err=las.middle_of(d); a=n.level("59",at,val); b=n.level("60",at,val)
            print(c["namn"],name,f"{a:.4f}",f"{b:.4f}",f"{mid:+.4f}",f"{err:.4f}"," ".join(f"{x:+.3f}" for x in d),sep="\t",file=f)
            diffs.append(mid);a59.append(a);a60.append(b)
        if diffs and (abs(las.median(diffs))>=0.02 or name=="bildrutan"): print(f"| {name} | {las.median(a59):.2f} | {las.median(a60):.2f} | {las.median(diffs):+.2f} | {min(diffs):+.2f} | {max(diffs):+.2f} |",file=m)
