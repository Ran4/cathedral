"""Trianglar vars ordning gar emot normalen: vand.py STRACKA..."""
from rot import HERE, IN, ROOT, TEX, UT
import sys, collections; sys.dont_write_bytecode=True; sys.path[:0]=[ROOT+'/scripts/tally']
import numpy as np, fronts, streets
for name in sys.argv[1:]:
    st=streets.STREETS[name]
    for h,c,meshes,*_,more in fronts.build(st):
        for vad,src in (('nara',meshes),('afar',more['far'])):
            for m,a in (src or {}).items():
                if not len(a['p']): continue
                p=a['p'].astype(float)[a['i']]; g=np.cross(p[:,1]-p[:,0],p[:,2]-p[:,0]); n=a['n'].astype(float)[a['i']].sum(1); d=(g*n).sum(1); ar=np.linalg.norm(g,axis=1); bad=(d<0)&(ar>1e-6)
                if bad.any():
                    q=p[bad].mean(1); print(name,vad,m,'vanda',int(bad.sum()),'av',len(p),'t.ex.',(q[:3]+np.array((st.middle[0],0,st.middle[1]))).round(1).tolist())
print('klart')
