"""Ytor med farg over 4, efter material och farg: farg.py STRACKA..."""
from rot import HERE, IN, ROOT, TEX, UT
import sys, collections
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets
for name in sys.argv[1:]:
    st=streets.STREETS[name]; M=np.array(st.middle,float)
    for h,c,meshes,*_,more in fronts.build(st):
        if not c&2: continue
        for var,ms in (('nara',meshes),('hall',more['far'] or {})):
            for m,a in ms.items():
                C=a['c'][:,:3]
                if not len(C): continue
                o=np.where(C.max(1)>4.0)[0]
                if not len(o): continue
                g=collections.defaultdict(list)
                for i in o: g[tuple(np.round(C[i],1))].append(a['p'][i])
                print(name,var,m,len(o),'horn, hogst',C.max().round(2))
                for k,v in sorted(g.items(),key=lambda e:-len(e[1]))[:4]:
                    p=np.mean(v,0); print('   ',tuple(map(float,k)),len(v),'vid',(p+[M[0],0,M[1]]).round(1).tolist())
