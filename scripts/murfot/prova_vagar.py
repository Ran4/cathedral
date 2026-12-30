import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import re, sys
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets
s=open(ROOT+'/src/city/fronts/tests.rs').read(); s=s[s.index('fn one_goes_in_at_the_gates_by_the_wall'):]; s=s[:s.index('for (name, view)')]
rows=re.findall(r'"(wall_\w+)",\s*&\[(.*?)\],\s*\[([-\d., ]+)\],\s*\)',s,re.S)
def hits(P,ring):
    ring=np.asarray(ring); e=np.roll(ring,-1,0)-ring; ok=np.ones(len(P),bool)
    for v in [(-y,x) for x,y in e]+[(1,0),(0,1)]:
        v=np.array(v,float); reach=.352*(abs(v[0])+abs(v[1])); a=ring@v; q=P@v; ok&=((a.min()-q)<reach)&((a.max()-q)>-reach)
    return ok
print(len(rows),'vagar')
for f,w,c in rows:
    W=np.array(re.findall(r'\[\s*([-\d.]+),\s*([-\d.]+)',w),float); C=np.array([float(x) for x in c.split(',')])[None]
    st=streets.STREETS[f]
    for city in (1,2):
        R=[np.array(t[3:],float).reshape(-1,2)+np.array(st.middle) for h,cities,*_,more in fronts.build(st) if cities&city for t in more.get('told',()) if t[0]=='thing']
        P=np.concatenate([a+(b-a)*np.linspace(0,1,101)[:,None] for a,b in zip(W,W[1:])])
        print(f,city,len(W),'i vagen',sum(int(hits(P,r).any()) for r in R),'kontroll',any(hits(C,r).any() for r in R))
