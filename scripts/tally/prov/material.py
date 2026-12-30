"""Per material i den enkla formen: hur ljus den ar mot det som den nara har i samma rutor. material.py GATA..."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys; sys.argv=[sys.argv[0]]+sys.argv[1:]; sys.path.insert(0,str(PROV))
import former as F
from former import *
acc={}
for name in sys.argv[1:]:
    P=read(ROOT/'assets/places'/(name+'.bin')); mid=P['middle']
    for h in sorted({f['house'] for f in P['fronts']}):
        fs=[f for f in P['fronts'] if f['house']==h and f['cities']&2 and f['far']]; ns=[f for f in P['fronts'] if f['house']==h and f['cities']&2]
        if not fs or h not in plan: continue
        near=cloud([b for f in ns for b in f['near']],0.); bod=body(h,mid)
        names=['oak','plaster','tile','dark','stone','cloth','cut','sack','paint','clay','iron','rope','hearth']
        far=[(cloud([b for f in fs for b in f['far'] if b['name']==m],0.),i+2) for i,m in enumerate(names) if any(b['name']==m and len(b['i']) for f in fs for b in f['far'])]
        out=fs[0]['out']; a0=np.arctan2(out[1],out[0]); alla=np.concatenate([near[0],bod[0]]+[c[0] for c,_ in far])
        for k in (0,1,7):
            az=a0+k*np.pi/4+.12; el=np.radians(5); d=np.array((np.cos(az)*np.cos(el),np.sin(el),np.sin(az)*np.cos(el))); x=np.array((-np.sin(az),0,np.cos(az))); y=np.cross(d,x); y=y if y[1]>0 else -y
            box=((alla@x).min()-.3,(alla@x).max()+.3),((alla@y).min()-.3,(alla@y).max()+.3)
            i1,c1,_,_=draw([(*bod,1),(*near,2)],(az,el),box); i2,c2,_,_=draw([(*bod,1)]+[(*c,i) for c,i in far],(az,el),box)
            for _,i in far:
                w=(i1==2)&(i2==i)
                if w.any(): a=acc.setdefault((name,names[i-2]),[0,0,0]); a[0]+=c1[w].sum(0); a[1]+=c2[w].sum(0); a[2]+=w.sum()
tot={}
for (g,m),a in acc.items():
    t=tot.setdefault(m,[0,0,0]); [t.__setitem__(i,t[i]+a[i]) for i in range(3)]
for (g,m),a in sorted(acc.items(),key=lambda k:k[0][::-1]): print('%-9s %-20s enkel/nara %.2f  farg %s  %6d rutor'%(m,g,(a[1]@lum)/(a[0]@lum),(a[1]/a[0]).round(2),a[2]))
for m,a in tot.items(): print('ALLA %-9s %.2f farg %s'%(m,(a[1]@lum)/(a[0]@lum),(a[1]/a[0]).round(2)))
