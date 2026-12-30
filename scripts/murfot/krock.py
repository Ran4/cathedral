"""Vad av mitt som ligger i murens pelare: krock.py [STRACKA...]"""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, json, collections
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
names=sys.argv[1:] or [s.name for s in streets.NORTH_WALL]
KANT=dict(x.split('=') for x in open(HERE+'/indata/kant.txt').read().split()); PE=json.load(open(HERE+'/indata/pelare-54.json'))
for name in names:
    st=streets.STREETS[name]; e=KANT[name]; c,way,_,into=w.side_of(int(e))
    for h,cities,meshes,*_,more in fronts.build(st):
        if not cities&2: continue
        for a,b,top,out in PE.get(e,()):
            hit=collections.Counter(); dd=[999,0]; ys=[99,-99]
            for m,x in meshes.items():
                p=x['p'].astype(float); i=np.array(x['i']).reshape(-1,3); q=p[:,[0,2]]+np.array(st.middle)-c; u,d=q@way,q@into-1.6
                U,D=u[i],d[i]; Y=p[:,1][i]-st.bank if 0 else p[:,1][i]; k=(U.max(1)>a)&(U.min(1)<b)&(D.min(1)<out)&(D.max(1)>-.5)&(Y.min(1)<top)
                if k.any(): hit[m]+=int(k.sum()); dd=[min(dd[0],float(U[k].min())),max(dd[1],float(U[k].max()))]; ys=[min(ys[0],float(Y[k].min())),max(ys[1],float(Y[k].max()))]
            if hit: print(name,'pelare u',a,'-',b,'topp',top,dict(hit),'u %.1f-%.1f'%tuple(dd),'y %.1f-%.1f'%tuple(ys))
