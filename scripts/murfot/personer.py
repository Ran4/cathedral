"""Alla i rollistan som borjar dagen for nara ett hinder i formerna: personer.py [STRACKA...]. Minst 0,61 m ar tryggt (0 = inne i det)."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, json, glob
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally',HERE]
import fronts, streets
from fronts import LEVEL,TERRACES
from plan55 import side
TRYGGT=0.61
P=[]
for f in glob.glob(ROOT+'/lore/characters/*/*.json'):
    d=json.load(open(f)); p=d.get('spawn_location')
    if isinstance(p,dict): P.append((_os.path.basename(f)[:5],d['name'],np.array((p['x'],p['z']),float)))
def nara(p,r):
    a,b=r,np.roll(r,-1,0); e=b-a; v=e[:,0]*(p[1]-a[:,1])-e[:,1]*(p[0]-a[:,0])
    if (v>0).all() or (v<0).all(): return 0.0
    t=np.clip(((p-a)*e).sum(1)/np.maximum((e*e).sum(1),1e-9),0,1); return float(np.hypot(*(p-a-t[:,None]*e).T).min())
fel=0
for name in sys.argv[1:] or [s.name for s in streets.NORTH_WALL]:
    st=streets.STREETS[name]; sett={}
    for h,cities,*_,more in fronts.build(st):
        for t in more.get('told',()):
            if t[0]!='thing': continue
            r=np.array(t[3:],float).reshape(-1,2)+np.array(st.middle)
            for i,n,p in P:
                if np.hypot(*(p-r.mean(0)))<15:
                    a=nara(p,r); key=(i,tuple(r.mean(0).round(1)))
                    if a<1.2: sett[key]=(a,i,n,p,r,sett.get(key,(0,)*6)[5]|cities)
    for a,i,n,p,r,c in sorted(sett.values(),key=lambda x:x[0]):
        fel+=a<TRYGGT; print('FEL' if a<TRYGGT else 'ok ',name,i,n,p.round(2).tolist(),'%.2f m fran hinder vid'%a,r.mean(0).round(1).tolist(),'stader',c)
print('personer i rollistan:',len(P),'for nara:',fel)
