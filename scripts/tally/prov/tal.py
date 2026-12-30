"""Trianglar och byte per gata och stad, nu och i 23d1440."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys,subprocess,io,struct; sys.path.insert(0,str(PROV))
from packlas import *
fran,till=[0,0],[0,0]
for g,P in all_packs().items():
    n={c:[sum(len(b['i']) for f in P['fronts'] if f['cities']&c for b in f[w]) for w in ('near','far')] for c in (1,2)}
    till[0]+=n[1][1]; till[1]+=n[2][1]
    print('%-22s nara %6d %6d  hall %5d %5d %s'%(g,n[1][0],n[2][0],n[1][1],n[2][1],'OVER' if max(n[1][1],n[2][1])>5000 or (max(n[1][0],n[2][0])>60000 and g!='the_cut') else ''))
print('hall alla',till)
