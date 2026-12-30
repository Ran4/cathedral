"""En snabb titt pa en stracka utan Blender: platta farger, sol och himmel, djup. titt.py STRACKA KANT ut.png u,d,h,mot_u,mot_d,mot_h,vinkel [far] ..."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, time
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
from fronts import TERRACES,LEVEL
from PIL import Image
ALB=dict(oak=(.098,.070,.048),plaster=(.378,.306,.182),dark=(.08,.07,.06),clay=(.0569,.0513,.0408),iron=(.03,.03,.03),rope=(.384,.340,.234),sack=(.332,.301,.257),cloth=(.364,.250,.103),cut=(.353,.308,.2325),stone=(.075,.070,.062),tile=(.10,.05,.035))
SUN=np.array((-.45,.75,.30)); SUN/=np.linalg.norm(SUN)
LANE=float(__import__('os').environ.get('LANE','19'))
def tone(c): 
    x=np.clip(c*3.4,0,None); x=(x*(2.51*x+.03))/(x*(2.43*x+.59)+.14); return np.clip(x,0,1)**(1/2.2)
def geom(name,far):
    street=streets.STREETS[name]; out=[]
    for h,cities,meshes,*_,more in fronts.build(street):
        if meshes and cities&TERRACES:
            for n,a in (more['far'] if far else meshes).items():
                i=a['i']; out.append((a['p'][i].astype(float), (a['c'][i][:,:,:3].mean(1))*np.array(ALB.get(n,(.2,.2,.2)))*(3.35 if n=='stone' else 1), n))
            house=h
    return house,np.concatenate([o[0] for o in out]),np.concatenate([o[1] for o in out])
def extra(land,u0,u1):
    T=[];C=[]
    def quad(a,b,c,d,col): T.extend([(a,b,c),(a,c,d),(c,b,a),(d,c,a)]); C.extend([col]*4)
    for u in np.arange(u0-6,u1+14,1.0):
        for d in np.arange(-0.1,30,1.0):
            quad(land.p(u,d),land.p(u+1,d),land.p(u+1,d+1),land.p(u,d+1),(.075,.060,.038) if d<LANE-2 or d>LANE+2 else (.075,.07,.062))
    for u in np.arange(u0-14,u1+14,4.0):
        s=land.side(); g=land.ground(u,0),land.ground(u+4,0)
        for y in np.arange(0,14,2.0): quad(s.at(u,g[0]+y),s.at(u+4,g[1]+y),s.at(u+4,g[1]+y+2),s.at(u,g[0]+y+2),np.array((.26,.225,.165))*(1+.06*((int(u/4)+int(y/2))%2)))
    return np.array(T),np.array(C)
def draw(T,C,eye,to,fov,W=960,H=540):
    f=to-eye; f/=np.linalg.norm(f); r=np.cross(f,(0,1,0)); r/=np.linalg.norm(r); u=np.cross(r,f); k=H/2/np.tan(np.radians(fov)/2)
    P=(T-eye)@np.stack([r,u,f],1); N=np.cross(T[:,1]-T[:,0],T[:,2]-T[:,0]); L=np.linalg.norm(N,axis=1); ok=L>1e-9; N/=np.maximum(L,1e-12)[:,None]
    face=(N*(eye-T[:,0])).sum(1)>0
    lit=C*(np.clip(N@SUN,0,None)[:,None]*np.array((1.0,.9,.72))+ (.35+.25*N[:,1:2])*np.array((.75,.85,1.0)))
    ok&=face&(P[:,:,2]>.15).all(1)
    img=np.tile(tone(np.array((.30,.42,.58))*.55),(H,W,1)); zb=np.full((H,W),1e9)
    X=W/2+P[:,:,0]/P[:,:,2]*k; Y=H/2-P[:,:,1]/P[:,:,2]*k; Zi=1/P[:,:,2]; col=tone(lit)
    ok&=(X.max(1)>0)&(X.min(1)<W)&(Y.max(1)>0)&(Y.min(1)<H)
    for i in np.where(ok)[0]:
        x,y=X[i],Y[i]; x0,x1=max(int(x.min()),0),min(int(x.max())+1,W-1); y0,y1=max(int(y.min()),0),min(int(y.max())+1,H-1)
        if x1<x0 or y1<y0: continue
        gx=np.arange(x0,x1+1)+.5; gy=(np.arange(y0,y1+1)+.5)[:,None]
        D=(y[1]-y[2])*(x[0]-x[2])+(x[2]-x[1])*(y[0]-y[2])
        if abs(D)<1e-9: continue
        a=((y[1]-y[2])*(gx-x[2])+(x[2]-x[1])*(gy-y[2]))/D; b=((y[2]-y[0])*(gx-x[2])+(x[0]-x[2])*(gy-y[2]))/D; c=1-a-b
        z=1/np.maximum(a*Zi[i,0]+b*Zi[i,1]+c*Zi[i,2],1e-9); m=(a>=0)&(b>=0)&(c>=0)&(z<zb[y0:y1+1,x0:x1+1])
        if m.any(): zb[y0:y1+1,x0:x1+1][m]=z[m]; img[y0:y1+1,x0:x1+1][m]=col[i]
    return Image.fromarray((img*255).astype(np.uint8))
if __name__=='__main__':
    t=time.time(); name,edge,out=sys.argv[1],int(sys.argv[2]),sys.argv[3]; far='far' in sys.argv; views=[tuple(map(float,a.split(','))) for a in sys.argv[4:] if ',' in a]
    h,T,C=geom(name,far); land=w.Foot(h,TERRACES,edge); us=[v[0] for v in views]+[v[3] for v in views]; E=extra(land,min(us)-10,max(us)+30); T=np.concatenate([T,E[0]]); C=np.concatenate([C,E[1]])
    ims=[draw(T,C,land.p(*v[:3]),land.p(*v[3:6]),v[6]) for v in views]; n=len(ims); c=2 if n>1 else 1; R=(n+c-1)//c
    sheet=Image.new('RGB',(960*c,540*R))
    for i,im in enumerate(ims): sheet.paste(im,(960*(i%c),540*(i//c)))
    sheet.save(out); print(out,len(T),'trianglar',round(time.time()-t,1),'s')
