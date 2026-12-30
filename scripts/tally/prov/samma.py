"""Bygger gator med tva versioner av scripts/tally och jamfor naten."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys,hashlib,json
sys.path.insert(0,sys.argv[1])
import fronts,streets
for g in sys.argv[2:]:
    m=hashlib.sha256()
    for h,c,k,*_,more in fronts.build(streets.STREETS[g]):
        m.update((h.id+str(c)).encode())
        for d in (k,more['far']):
            for n in sorted(d):
                for a in ('p','n','uv','c','i'):
                    if a in d[n]: m.update(d[n][a].tobytes())
    print(g,m.hexdigest()[:12])
