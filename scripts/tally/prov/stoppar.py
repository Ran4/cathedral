"""Spegel av what_stands_on_the_street_stops_a_body och leaves_its_houses for kyrkans gard, direkt ur byggaren (utan Blender)."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys; sys.path[:0]=[str(TALLY)]; sys.dont_write_bytecode=True
import numpy as np, fronts, streets, parish
from collections import Counter
st=streets.STREETS['parish_close']; made=[m for m in fronts.build(st) if m[2]]
def inring(p,r):
    r=np.array(r); a,b=r,np.roll(r,-1,0); f=False
    for (x0,z0),(x1,z1) in zip(a,b):
        if (z0>p[1])!=(z1>p[1]) and p[0]<(x1-x0)*(p[1]-z0)/(z1-z0)+x0: f=not f
    if f: return 0.
    d=b-a; t=np.clip(((p-a)*d).sum(1)/(d*d).sum(1),0,1); return np.linalg.norm(p-a-d*t[:,None],axis=1).min()
tot=0
for h,c,m,cov,panes,tents,more in made:
    land=parish.Land(h,c); rings=[(np.array(t[3:]).reshape(-1,2),t[1],t[2]) for t in more['told'] if t[0]=='thing']
    print(h.id,'stad',c,'hinder',len(rings),'tak',[tuple(round(float(x),2) for x in t) for t in tents],'krokar',[tuple(round(float(e),2) for e in t[1:]) for t in more['told'] if t[0]=='hook'])
    mx=max(np.hypot(a['p'][:,0],a['p'][:,2]).max() for a in m.values()); print('  langst bort',round(float(mx),1))
    for name,a in m.items():
        if name=='plaster': continue
        bad=[]
        P=np.unique(np.round(a['p'].astype(float),3),axis=0)
        for p in P:
            g=land.under(p)-land.bank  # spelet raknar fran marken utan bank
            if p[1]-g>2.58 or p[1]-g<0.22: continue
            tot+=1
            if not any(inring(p[[0,2]],r)<.01 and lo-.01<p[1]<hi+.01 for r,lo,hi in rings): bad.append((round(float(p[0])+st.middle[0],1),round(float(p[1]-g),2),round(float(p[2])+st.middle[1],1)))
        if bad: print('  UTANFOR',name,len(bad),Counter((round(b[0]),round(b[2])) for b in bad).most_common(8),bad[:3])
print('horn',tot)
