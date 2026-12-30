"""Hindren i kyrkans gard till folk: plats, matt och hojd over marken i varje stad. Skriver hinder-kyrkans-gard.tsv."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys; sys.path[:0]=[str(TALLY)]; sys.dont_write_bytecode=True
import numpy as np, fronts, streets, parish
st=streets.STREETS['parish_close']; M=np.array(st.middle); rader=['stad\thus\tx\tz\tlangd_m\tbredd_m\thogsta_over_marken_m\tunder_kna\thorn']
for h,c,m,*_,more in fronts.build(st):
    land=parish.Land(h,c) if c else None
    for t in more['told']:
        if t[0]!='thing': continue
        r=np.array(t[3:]).reshape(-1,2)+M; k=r.mean(0)
        e=np.roll(r,-1,0)-r; a=e[np.hypot(*e.T).argmax()]; a=a/np.hypot(*a); s=(r-k)@np.stack([a,[-a[1],a[0]]],1); d=np.ptp(s,axis=0)
        top=float(t[2])-min(land.y(*q)-land.bank for q in r)
        rader.append('\t'.join([{1:'platt',2:'klattrande',3:'bada'}[c],h.id,'%.1f'%k[0],'%.1f'%k[1],'%.1f'%max(d),'%.1f'%min(d),'%.2f'%top,'ja' if top<.5 else 'nej',' '.join('%.2f,%.2f'%tuple(q) for q in r)]))
open(TALLY/'indata/hinder-kyrkans-gard.tsv','w').write('\n'.join(rader)+'\n'); print(len(rader)-1); print('\n'.join(r.rsplit('\t',1)[0] for r in rader[:42]))
