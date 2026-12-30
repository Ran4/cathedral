"""Lösa delar i de packade filerna (plana staden) vars lagsta punkt ligger over den mark man ser dar: gatsten 0.024, plats 0.012, annars jord -0.035.
Bara delar som inte ror nagot som sitter lagre. uv run ... svavar_alla.py GATA..."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys; sys.path[:0]=[str(PROV),str(TALLY)]; sys.dont_write_bytecode=True
import numpy as np, parish
from packlas import *
from collections import Counter
P=all_packs(); alla=sys.argv[1:] or sorted(P)
for g in alla:
    Q=P[g]; M=np.array(Q['middle'],float); tot=0; bad=[]
    for f in Q['fronts']:
        if not f['cities']&1: continue
        lo,hi,na=[],[],[]
        for b in f['near']:
            p=np.round(np.asarray(b['p'],float),3); I=np.asarray(b['i']).reshape(-1,3)
            u,inv=np.unique(p,axis=0,return_inverse=True); inv=inv.ravel(); T=inv[I]
            lab=np.arange(len(u))
            while True:
                m=lab[T].min(1); new=lab.copy()
                for k in range(3): np.minimum.at(new,T[:,k],m)
                new=new[new]
                if (new==lab).all(): break
                lab=new
            o=np.argsort(lab,kind='stable'); s=lab[o]; cut=np.r_[0,np.where(np.diff(s))[0]+1]
            lo.append(np.minimum.reduceat(u[o],cut)); hi.append(np.maximum.reduceat(u[o],cut)); na+= [b['name'] if 'name' in b else b.get('m','?')]*len(cut)
        if not lo: continue
        lo,hi=np.concatenate(lo),np.concatenate(hi); tot+=len(lo)
        c=(lo+hi)/2
        for i in np.where((lo[:,1]>-0.02)&(lo[:,1]<0.45))[0]:
            y=parish.laid(round((c[i,0]+M[0])*4)/4,round((c[i,2]+M[1])*4)/4); d=lo[i,1]-y
            if d<0.03: continue
            t=((lo<=hi[i]+.012)&(hi>=lo[i]-.012)).all(1); t[i]=False
            if (lo[t,1]<lo[i,1]-.004).any(): continue
            bad.append((round(float(d),3),na[i],f['house'],round(float(c[i,0]+M[0]),1),round(float(c[i,2]+M[1]),1),tuple(np.round(hi[i]-lo[i],2).tolist())))
    k=Counter('%.2f'%(round(b[0]*50)/50) for b in bad)
    print('%-22s delar %6d svavar %4d'%(g,tot,len(bad)),dict(k.most_common(4)))
    for b in sorted(bad,key=lambda b:-max(b[5]))[:4]: print('     ',b)
