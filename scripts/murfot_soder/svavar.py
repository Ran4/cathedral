"""Det som slutar strax over jorden utan att nagot som star pa den nar det: svavar.py [STRACKA...]
Jorden ar den man ser, 3,5 cm under det man gar pa (Foot.y). Bara den nara formen."""
from rot import HERE, IN, ROOT, TEX, UT
import sys, collections
import numpy as np
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
from fronts import LEVEL, TERRACES
KANT=dict(x.split('=') for x in open(IN+'/kant.txt').read().split())
names=sys.argv[1:] or [s.name for s in streets.SOUTH_WALL]; summa=0
for name in names:
    st=streets.STREETS[name]; e=int(KANT[name]); c,way,_,into=w.side_of(e)
    for h,cities,meshes,*_ in fronts.build(st):
        if not meshes: continue
        for city in (LEVEL,TERRACES):
            if not cities&city: continue
            foot=w.Foot(h,city,e); B=[]
            for m,a in meshes.items():
                p=a['p'].astype(float); t=a['i'].astype(int)
                if not len(p): continue
                _,same=np.unique(np.round(p,3),axis=0,return_inverse=True); same=same.ravel(); n=same.max()+1; q=same[t]
                G=coo_matrix((np.ones(len(q)*2),(np.r_[q[:,0],q[:,1]],np.r_[q[:,1],q[:,2]])),shape=(n,n)); _,lab=connected_components(G,directed=False); lab=lab[same]
                g=np.array([foot.under(v) for v in p]); gap=p[:,1]-g
                for L in range(lab.max()+1):
                    o=lab==L; v=p[o]; k=int(np.argmin(gap[o])); B.append((m,v.min(0),v.max(0),float(gap[o][k]),v[k]))
            lo=np.array([b[1] for b in B]); hi=np.array([b[2] for b in B]); gap=np.array([b[3] for b in B]); fast=gap<=.004
            # Det som nas av nagot fast star ocksa fast.
            while True:
                nytt=False
                for i in np.flatnonzero(~fast):
                    if gap[i]>3: continue
                    if (fast&(lo-.03<=hi[i]).all(1)&(hi+.03>=lo[i]).all(1)).any(): fast[i]=True; nytt=True
                if not nytt: break
            bad=[i for i in np.flatnonzero(~fast) if gap[i]<.35]; summa+=len(bad); grupp=collections.defaultdict(list)
            for i in bad:
                p=B[i][4]; mp=p[[0,2]]+np.array(st.middle); grupp[(B[i][0],int(((mp-c)@way)//2*2),int(((mp-c)@into-1.6)//2*2))].append((round(float(gap[i]),3),round(float((mp-c)@way),1),round(float((mp-c)@into-1.6),1)))
            print(name,'platt' if city==LEVEL else 'klattrande','delar',len(B),'svavar',len(bad),[(k[0],len(v),min(v),max(v)[0]) for k,v in sorted(grupp.items(),key=lambda x:-len(x[1]))[:7]])
print('summa',summa)
