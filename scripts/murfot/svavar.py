"""Delar som inte hanger ihop med marken: svavar.py [STRACKA...]. Ytor som delar horn ar en del. Delar som ror vid varandra (2,5 cm) bar varandra."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components as cc
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
from fronts import TERRACES
KANT=dict(x.split('=') for x in open(HERE+'/indata/kant.txt').read().split())
names=sys.argv[1:] or [s.name for s in streets.NORTH_WALL]
for name in names:
    st=streets.STREETS[name]; e=int(KANT[name]); c,way,_,into=w.side_of(e)
    for h,cities,meshes,*_ in fronts.build(st):
        if not cities&TERRACES or not meshes: continue
        foot=w.Foot(h,TERRACES,e); P=[];T=[];M=[];n=0
        for m,a in meshes.items():
            p=a['p'].astype(float); i=np.array(a['i']).reshape(-1,3); P.append(p); T.append(i+n); M+=[m]*len(i); n+=len(p)
        P=np.concatenate(P); T=np.concatenate(T); M=np.array(M)
        _,inv=np.unique(np.round(P/.004).astype(int),axis=0,return_inverse=True); inv=inv.ravel(); t=inv[T]; k=inv.max()+1
        g=coo_matrix((np.ones(2*len(t)),(np.r_[t[:,0],t[:,1]],np.r_[t[:,1],t[:,2]])),shape=(k,k)); _,lab=cc(g,directed=False); lt=lab[t[:,0]]
        ids=np.unique(lt); ren=-np.ones(lab.max()+1,int); ren[ids]=np.arange(len(ids)); lt=ren[lt]; N=len(ids)
        lo=np.full((N,3),1e9); hi=np.full((N,3),-1e9)
        for q in range(3): np.minimum.at(lo,lt,P[T[:,q]]); np.maximum.at(hi,lt,P[T[:,q]])
        gr=np.array([foot.under(p) for p in P]); lift=np.full(N,1e9)
        for q in range(3): np.minimum.at(lift,lt,(P[:,1]-gr)[T[:,q]])
        # muren bar det som ror vid den
        uv=P[:,[0,2]]+np.array(st.middle)-c; d=uv@into-1.6; u=uv@way; dm=np.full(N,1e9)
        for q in range(3): np.minimum.at(dm,lt,d[T[:,q]])
        ok=(lift<=.012)|(dm<=.03)
        A=[];B=[]; o=np.argsort(lo[:,0]); eps=.025
        for a in range(N):
            hit=np.flatnonzero((lo[:,0]<=hi[a,0]+eps)&(hi[:,0]>=lo[a,0]-eps)&(lo[:,1]<=hi[a,1]+eps)&(hi[:,1]>=lo[a,1]-eps)&(lo[:,2]<=hi[a,2]+eps)&(hi[:,2]>=lo[a,2]-eps)); A+=[a]*len(hit); B+=hit.tolist()
        _,grp=cc(coo_matrix((np.ones(len(A)),(A,B)),shape=(N,N)),directed=False); good=np.zeros(grp.max()+1,bool); np.logical_or.at(good,grp,ok); bad=np.flatnonzero(~good[grp])
        print(name,'delar',N,'svavar',len(bad)); seen=set()
        for b in bad:
            if grp[b] in seen: continue
            seen.add(grp[b]); mem=np.flatnonzero(grp==grp[b]); tr=np.isin(lt,mem); j=T[tr].ravel(); tr.sum()>6 and print('   ',sorted(set(M[tr])),'u%.2f d%.2f over marken %.3f, storlek %s, %d ytor'%(u[j].mean(),d[j].mean(),lift[mem].min(),np.round(hi[mem].max(0)-lo[mem].min(0),2).tolist(),tr.sum()))
