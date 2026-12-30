"""Provet what_stands_on_the_street_stops_a_body i Python: horn som ingen solid tacker. stoppar.py [STRACKA...]"""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, collections
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
from parish import Land
from fronts import LEVEL,TERRACES
names=sys.argv[1:] or [s.name for s in streets.NORTH_WALL]
def inring(P,r,eps):
    r=np.array(r); n=len(r); A=r; B=np.roll(r,-1,0); ar=np.sum(A[:,0]*B[:,1]-B[:,0]*A[:,1]); s=1 if ar>0 else -1
    ok=np.ones(len(P),bool)
    for a,b in zip(A,B):
        e=b-a; L=np.hypot(*e)
        if L<1e-9: continue
        ok&=s*(e[0]*(P[:,1]-a[1])-e[1]*(P[:,0]-a[0]))/L>-eps
    return ok
total=0
for name in names:
    st=streets.STREETS[name]
    for h,cities,meshes,*_,more in fronts.build(st):
        if not meshes: continue
        things=[t for t in more['told'] if t[0]=='thing']
        for city in (LEVEL,TERRACES):
            if not cities&city: continue
            land=Land(h,city); bad=collections.Counter(); ex={}; n=0
            P=[];M=[]
            for m,a in meshes.items():
                if m in ('plaster','cloth'): continue
                P.append(a['p'].astype(float)); M+=[m]*len(a['p'])
            P=np.concatenate(P); M=np.array(M)
            g=np.array([land.under(p) for p in P]) if city==TERRACES else np.full(len(P),st.bank)
            low=(P[:,1]-g>=.22)&(P[:,1]-g<=2.62); P,M=P[low],M[low]
            cover=np.zeros(len(P),bool)
            for t in things:
                ring=np.array(t[3:],float).reshape(-1,2); cover|=inring(P[:,[0,2]],ring,.0099)&(P[:,1]>t[1]-.01)&(P[:,1]<t[2]+.01)
            for p,m in zip(P[~cover],M[~cover]):
                mp=p[[0,2]]+np.array(st.middle); e=int(open(HERE+'/indata/kant.txt').read().split(name+'=')[1].split()[0]); c,way,_,into=w.side_of(e); u=(mp-c)@way; d=(mp-c)@into-1.6
                key=(m,int(u//2*2),int(d//2*2)); bad[key]+=1; ex.setdefault(key,(round(float(u),2),round(float(d),2),round(float(p[1]-land.under(p)),2)))
            total+=(~cover).sum()
            if city==TERRACES or (~cover).sum(): print(name,'platt' if city==LEVEL else 'klattrande','horn',len(P),'utan hinder',int((~cover).sum()),[(k,v,ex[k]) for k,v in bad.most_common(12)])
print('summa',total)
