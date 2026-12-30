"""Platserna till 55, norr och oster: ytor i (kant, u, d) eller i kartans matt, och kontroll mot bada gangnaten."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
_os.makedirs(HERE + '/ut', exist_ok=True)
import json, sys
import numpy as np
sys.path.insert(0,HERE)
from strip import RING,C,H,R,P
import karta
from PIL import Image, ImageDraw, ImageFont
def side(e):
    a,b=RING[e],RING[(e+1)%len(RING)]; L=np.hypot(*(b-a)); d=(b-a)/L; n=np.array((-d[1],d[0]))
    return a,d,L,n if n@(RING.mean(0)-a)>0 else -n
def pt(e,u,d):
    a,w,_,n=side(e); return a+w*u+n*(1.6+d)
def box(e,u0,u1,d0,d1): return [pt(e,u0,d0),pt(e,u1,d0),pt(e,u1,d1),pt(e,u0,d1)]
def strip(e,pts,t=.16):
    out=[]
    for (u,d),(v,f) in zip(pts,pts[1:]):
        a,b=pt(e,u,d),pt(e,v,f); w=(b-a)/np.hypot(*(b-a)); s=np.array((-w[1],w[0]))*t/2; out.append([a+s,b+s,b-s,a-s])
    return out
# (plats, sort, ytor). sort: hinder, mjuk (stoppar ingen), over (over huvudet)
A=[]
def add(place,kind,name,rings): A.append((place,kind,name,[np.array(r) for r in (rings if isinstance(rings[0][0],(list,np.ndarray)) and np.ndim(rings[0])==2 else [rings])]))
exec(open(HERE+'/indata/platser55.py').read())
NETS=[]
for f in ('assets/world/terraces/navigation.json','assets/world/navigation.json'):
    N=json.loads((R/f).read_text()); NETS.append((N,np.array(N['nodes'],float)))
def segd(p,a,b):
    ab=b-a; t=np.clip(((p-a)@ab)/max(ab@ab,1e-9),0,1); return np.hypot(*(p-a-ab*t))
def inside(p,r):
    s=False
    for a,b in zip(r,np.roll(r,-1,0)):
        if (a[1]>p[1])!=(b[1]>p[1]) and p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0]: s=not s
    return s
def ringseg(r,a,b):
    n=max(2,int(np.hypot(*(b-a))/.3)+1)
    best=99
    for t in np.linspace(0,1,n):
        p=a+(b-a)*t
        if inside(p,r): return 0.
        best=min(best,min(segd(p,x,y) for x,y in zip(r,np.roll(r,-1,0))))
    return best
def bay(c):
    m=np.mean(c,0)
    return len(c)==4 and any(abs((m-side(e)[0])@side(e)[3])<1.2 and -5<(m-side(e)[0])@side(e)[1]<side(e)[2]+5 and np.ptp(np.array(c),0).max()<14 for e in range(len(RING)))
HP=[(h['id'],np.array(h['polygon'],float)) for h in H]+[('hinder %d'%i,np.array(c,float)) for i,c in enumerate(C) if not bay(c)]
def check():
    bad=0
    for place,kind,name,rings in A:
        if kind!='hinder': continue
        lo=np.min([r.min(0) for r in rings],0)-6; hi=np.max([r.max(0) for r in rings],0)+6
        best=[]
        for N,n in NETS:
            e=np.array([(i,j) for i,j,_ in N['edges']]); w=np.array([x[2] for x in N['edges']])
            m=((np.minimum(n[e[:,0]],n[e[:,1]])<hi)&(np.maximum(n[e[:,0]],n[e[:,1]])>lo)).all(1)
            d=min([ (ringseg(r,n[i],n[j]),i,j) for (i,j) in e[m] for r in rings],default=(99,0,0)); best.append(round(float(d[0]),2))
            dn=[n[q['node']] for q in N['doors']]; dd=min([min(segd(p,x,y) for x,y in zip(r,np.roll(r,-1,0))) if not inside(p,r) else 0 for p in dn if (p>lo).all() and (p<hi).all() for r in rings],default=99); best.append(round(float(dd),2))
            sp=[np.array(s['xz']) for q in N['resident_places']['patches'] for s in q['spots']]+[np.array(s['spot']['xz']) for s in N['resident_places']['shelter_spots']]
            ds=min([min(segd(p,x,y) for x,y in zip(r,np.roll(r,-1,0))) if not inside(p,r) else 0 for p in sp if (p>lo).all() and (p<hi).all() for r in rings],default=99); best.append(round(float(ds),2))
        hit=sorted({i for i,q in HP if (q.min(0)<hi).all() and (q.max(0)>lo).all() for r in rings if any(inside(p,q) for p in r) or any(inside(p,r) for p in q)})
        ok=best[0]>=1.2 and best[3]>=1.2 and best[1]>=1.5 and best[4]>=1.5 and best[2]>=.6 and best[5]>=.6
        if not ok or hit: bad+=1
        print('OK ' if ok and not hit else 'FEL',place,name,'| gang',best[0],best[3],'dorr',best[1],best[4],'star',best[2],best[5],hit[:4])
    print('fel:',bad,'av',sum(k=='hinder' for _,k,_,_ in A))
COL=dict(hinder=(178,60,40),mjuk=(96,140,60),over=(60,90,190))
def drawn(d,T,S):
    for place,kind,name,rings in A:
        for r in rings:
            q=[T(*p) for p in r]
            if kind=='over': d.line(q,fill=COL[kind],width=3)
            else: d.polygon(q,fill=COL[kind] if kind=='hinder' else (176,200,140),outline=(60,30,20))
    seen=set()
    for place,kind,name,rings in A:
        if (place,name) in seen or name.startswith('.'): continue
        seen.add((place,name)); p=np.mean(rings[len(rings)//2],0); u,v=T(*p); d.text((u+5,v-6),name,fill=(20,20,20),font=karta.FS)
def gaps():
    lane={0:14,1:16,2:20,3:20}
    for e,(lo,hi) in {0:(140,249),1:(0,547),2:(0,97),3:(0,542)}.items():
        a,w,L,n=side(e); iv=[]
        for src,rings in [(name,r) for _,k,name,r in A if k!='mjuk']+[(i,[q]) for i,q in HP if i.startswith(('omb','gate','named'))]+[('tornhus',[np.array([(184,-462),(172,-462),(172,-454),(184,-454)],float)])]:
            for r in rings:
                u=(r-a)@w; d=(r-a)@n-1.6
                if d.min()<lane[e] and d.max()>-3 and u.max()>lo and u.min()<hi: iv.append((max(u.min(),lo),min(u.max(),hi),src))
        iv.sort(); at=lo; out=[]; last='start'
        for u0,u1,s in iv:
            if u0-at>22: out.append((round(u0-at),last,s,[int(v) for v in (a+w*at).round()]))
            if u1>at: at,last=u1,s
        if hi-at>22: out.append((round(hi-at),last,'slut',[int(v) for v in (a+w*at).round()]))
        print('kant',e,'luckor over 22 m:',out)
if __name__=='__main__':
    check(); gaps()
    if len(sys.argv)>1:
        karta.draw(HERE+'/ut/pn0.png',300,360,60,205,S=9,extra=drawn); karta.draw(HERE+'/ut/pn1.png',300,360,-120,60,S=9,extra=drawn); karta.draw(HERE+'/ut/pn2.png',295,355,-260,-100,S=9,extra=drawn)
        karta.draw(HERE+'/ut/po1.png',85,290,-478,-405,S=9,flip=True,extra=drawn); karta.draw(HERE+'/ut/po2.png',-110,95,-478,-420,S=9,flip=True,extra=drawn); karta.draw(HERE+'/ut/po3.png',-215,-60,-478,-420,S=9,flip=True,extra=drawn)
