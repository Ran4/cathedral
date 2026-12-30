"""Spegel av a_yard_changes_its_form_far_from_all_that_stands_there: hur langt fran gardens mitt det langst bort star, ur de packade filerna."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys; sys.path.insert(0,str(PROV))
from packlas import *
for g in ('wool_yards','north_cross_yards','green_stores','ilvane_nursery','parish_close'):
    P=all_packs()[g]; ch=P['change']; print(g,'byte',ch,'nycklar',[k for k in P if k!='fronts'],[k for k in P['fronts'][0] if k not in('near','far')])
    if not ch: continue
    for s in sorted({f['stretch'] for f in P['fronts']}):
        x=np.concatenate([b['p'][:,[0,2]] for f in P['fronts'] if f['stretch']==s for b in f['near']]); m=np.zeros(2) if len({f['stretch'] for f in P['fronts']})==1 else (x.min(0)+x.max(0))/2  # en strackas mitt ar filens; annars husvaggarnas, har bara ungefar
        for w in ('near','far'):
            q=[b['p'][:,[0,2]] for f in P['fronts'] if f['stretch']==s for b in f[w]]
            if q: r=np.hypot(*(np.concatenate(q)-m).T).max(); print('  stracka',s,w,round(float(r),1),'ROTT' if ch<=r+34 else 'ok')
