"""Var travarna star: speglar build_street_props_for i src/city/mod.rs."""
import json, sys; sys.dont_write_bytecode=True
import numpy as np
W=str(__import__('pathlib').Path(__file__).resolve().parents[2])+'/'
def stable(t):
    h=2166136261
    for c in t.encode(): h=((h^c)*16777619)&0xFFFFFFFF
    return h
rol=lambda h,n: ((h<<n%32)|(h>>(32-n%32)))&0xFFFFFFFF if n%32 else h
def doors():
    return {d['building']:d['edge'] for d in json.load(open(W+'assets/world/navigation.json'))['doors']}
def inside(p,r):
    c=False
    for a,b in zip(r,np.roll(r,-1,0)):
        if (a[1]>p[1])!=(b[1]>p[1]) and p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0]: c=not c
    return c
def spots(edges):
    out=[]
    for b in json.load(open(W+'lore/places/ombreval_buildings.json'))['buildings']:
        if b['id'] not in edges: continue
        r=np.array(b['polygon'],float); e=edges[b['id']]; a,q=r[e],r[(e+1)%len(r)]; L=np.linalg.norm(q-a)
        if L<4.5: continue
        d=(q-a)/L; n=np.array((d[1],-d[0])); 
        if inside(a+d*L/2+n*.5,r): n=-n
        h=rol(stable(b['id']),9)
        if h%3==0: continue
        for s in range(2 if h%5<2 else 1):
            side=1. if (s==0)==(h%2==0) else -1.
            sh=rol(h,5+s*7)^0xA5A55A5A
            if sh%4==3: out.append((b['id'],a+d*L/2+d*side*(1.6+(sh%90)/100)+n*.55,d,n))
    return out
if __name__=='__main__':
    S=spots(doors()); print('travar',len(S))
    for w,(x,z) in dict(RC02=(-314.2,-91.0),RC04=(-274.5,-89.0),BY02=(-276.4,84.5)).items():
        for i,p,d,n in sorted(S,key=lambda s:np.linalg.norm(s[1]-(x,z)))[:4]: print(w,i,p.round(2),'fran kameran',round(float(np.linalg.norm(p-(x,z))),1),'utat',n.round(2))
