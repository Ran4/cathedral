"""Jamfor den nara och den enkla formen av fronterna i silhuett och farg, fran atta hall, ett hus i taget.
uv run ... former.py [GATA ...] [--bild GATA HUS VINKEL]"""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys, json; sys.path.insert(0,str(PROV))
from packlas import *
from PIL import Image

plan={b['id']:b for b in json.loads((ROOT/'lore/places/ombreval_buildings.json').read_text())['buildings']}
PX=0.12
lin=lambda v: np.where(v<=0.04045,v/12.92,((v+0.055)/1.055)**2.4)
def mean(path): 
    a=np.asarray(Image.open(path).convert('RGB').resize((64,64)),float)/255; return lin(a).reshape(-1,3).mean(0)
T=str(TALLY.parents[1]/'assets/textures')+'/'; R=str(TALLY/'indata')+'/'
import os
ALB=dict(oak=np.array((.78,.82,.90))*mean(R+'coswald_oak.png'), tile=np.array((.46,.56,.66))*mean(R+'coswald_tile.png')*.363, plaster=lin(np.array((.86,.81,.70)))*mean(T+'ombreval_plaster.png'), dark=np.array((.08,.07,.06)),
 clay=(.0569,.0513,.0408), iron=(.0045,.0049,.0049), rope=(.384,.34,.234), sack=(.332,.301,.257), cloth=(.364,.25,.103), cut=(.353,.308,.2325), stone=lin(np.array((.72,.69,.65)))*mean(T+'ombreval_fieldstone.png')*3.35, paint=(.25,.2,.15), hearth=(.3,.2,.1), glow=(1,.5,.2), flame=(0,0,0))
def points(p,i,c,alb):
    a,b,d=p[i[:,0]],p[i[:,1]],p[i[:,2]]; ca,cb,cd=c[i[:,0],:3],c[i[:,1],:3],c[i[:,2],:3]
    n=np.cross(b-a,d-a); L=np.max([np.linalg.norm(b-a,axis=1),np.linalg.norm(d-a,axis=1),np.linalg.norm(d-b,axis=1)],0)
    # Smala trianglar: rakna med kortsidan i ena led.
    out=[]
    k=np.minimum(np.maximum(1,np.ceil(L/(PX*.8))).astype(int),200)
    for v in np.unique(k):
        m=k==v
        s,t=np.meshgrid(np.arange(v+1),np.arange(v+1),indexing='ij'); g=s+t<=v; s,t=(s[g]/v)[None,:,None],(t[g]/v)[None,:,None]
        q=a[m][:,None]*(1-s-t)+b[m][:,None]*s+d[m][:,None]*t; w=ca[m][:,None]*(1-s-t)+cb[m][:,None]*s+cd[m][:,None]*t
        nn=np.repeat(n[m][:,None],s.shape[1],1)
        out.append((q.reshape(-1,3),w.reshape(-1,3)*alb,nn.reshape(-1,3)))
    return [np.concatenate(x) for x in zip(*out)]
def cloud(bs,step):
    o=[points(b['p'].astype(float)+step,b['i'],b['c'].astype(float),np.array(ALB[b['name']],float)) for b in bs if b['name']!='flame' and len(b['i'])]
    return [np.concatenate(x) for x in zip(*o)]
def body(h,mid,lift=0.0):
    b=plan[h]; q=np.array(b['polygon'],float)-mid; e=b['levels']*3.15+.45; P=[];I=[]
    for k in range(4):
        x,y=q[k],q[(k+1)%4]; f=len(P); P+=[(x[0],-3,x[1]),(y[0],-3,y[1]),(y[0],e,y[1]),(x[0],e,x[1])]; I+=[(f,f+1,f+2),(f,f+2,f+3),(f,f+2,f+1),(f,f+3,f+2)]
    f=len(P); P+=[(x[0],e,x[1]) for x in q]; I+=[(f,f+1,f+2),(f,f+2,f+3),(f,f+2,f+1),(f,f+3,f+2)]
    P=np.array(P); return points(P,np.array(I),np.full((len(P),3),.5),np.ones(3))
def draw(sets,view,box):
    """sets: [(punkter,farg,normal,id)], bakifran bort; ger id och farg per ruta."""
    az,el=view; d=np.array((np.cos(az)*np.cos(el),np.sin(el),np.sin(az)*np.cos(el))) # mot ogat
    x=np.array((-np.sin(az),0,np.cos(az))); y=np.cross(d,x); y=y if y[1]>0 else -y
    (u0,u1),(v0,v1)=box; W,H=int((u1-u0)/PX)+1,int((v1-v0)/PX)+1
    P=np.concatenate([s[0] for s in sets]); C=np.concatenate([s[1] for s in sets]); N=np.concatenate([s[2] for s in sets]); K=np.concatenate([np.full(len(s[0]),s[3]) for s in sets])
    m=N@d>0; P,C,K=P[m],C[m],K[m]
    u=((P@x-u0)/PX).astype(int); v=((P@y-v0)/PX).astype(int); m=(u>=0)&(u<W)&(v>=0)&(v<H); P,C,K,u,v=P[m],C[m],K[m],u[m],v[m]
    z=P@d; o=np.argsort(z,kind='stable'); cell=(v*W+u)[o]
    ID=np.zeros(W*H,int); COL=np.zeros((W*H,3)); ID[cell]=K[o]; COL[cell]=C[o]
    return ID.reshape(H,W)[::-1],COL.reshape(H,W,3)[::-1],x,y
def close(m):
    # Stang enstaka tomma rutor mellan punkter.
    n=sum(np.roll(m,s,a) for s in (1,-1) for a in (0,1)); return m|(n>=3)
def blobs(m):
    """Storsta sammanhangande flacken, som antal rutor av 3x3 helt fyllda."""
    e=m.copy()
    for s in (1,-1):
        for a in (0,1): e&=np.roll(m,s,a)
    return e.sum()
lum=np.array((.2126,.7152,.0722))
if __name__=='__main__':
    only=[a for a in sys.argv[1:] if not a.startswith('--')]; packs=all_packs(); show='--bild' in sys.argv
    if show: gata,hus,vin=only; only=[gata]
    tot=[]
    for name in only or packs:
        P=packs[name]
        if not P['change']: continue
        mid=P['middle']; houses=sorted({f['house'] for f in P['fronts']})
        for h in houses:
            fs=[f for f in P['fronts'] if f['house']==h and f['cities']&2 and f['far']]
            ns=[f for f in P['fronts'] if f['house']==h and f['cities']&2]
            if not fs or (show and h!=hus): continue
            st=lambda f:np.array((0.,0.,0.))
            near=cloud([b for f in ns for b in f['near']],0.); far=cloud([b for f in fs for b in f['far']],0.); bod=body(h,mid) if h in plan else None
            alla=np.concatenate([near[0],far[0]]+([bod[0]] if bod else []))
            res=[]
            out=fs[0]['out']; a0=np.arctan2(out[1],out[0])
            for k in range(8):
                az=a0+k*np.pi/4+.12; el=np.radians(5)
                if show and k!=int(vin): continue
                d=np.array((np.cos(az)*np.cos(el),np.sin(el),np.sin(az)*np.cos(el))); x=np.array((-np.sin(az),0,np.cos(az))); y=np.cross(d,x); y=y if y[1]>0 else -y
                box=((alla@x).min()-.3,(alla@x).max()+.3),((alla@y).min()-.3,(alla@y).max()+.3)
                B=[(*bod,1)] if bod else []
                i1,c1,_,_=draw(B+[(*near,2)],(az,el),box); i2,c2,_,_=draw(B+[(*far,2)],(az,el),box)
                n,f=close(i1>0),close(i2>0); lost,more=n&~f,f&~n
                w=(i1==2)&(i2==2); L1=(c1@lum)[w&n&f].mean() if (w&n&f).any() else 0; L2=(c2@lum)[w&n&f].mean() if (w&n&f).any() else 0
                res.append((k*45,blobs(lost)*PX*PX,blobs(more)*PX*PX,lost.sum()*PX*PX,more.sum()*PX*PX,L2/max(L1,1e-9),(w&n&f).sum()*PX*PX,L1,L2))
                if show:
                    t=lambda c:(255*np.clip(1.6*c,0,1)**(1/2.2)).astype(np.uint8); z=np.zeros_like(c1); z[lost]=(1,0,0); z[more]=(0,1,0); z[(n&f)]=.2
                    Image.fromarray(np.concatenate([t(c1),t(c2),(255*z).astype(np.uint8)],1)).resize((3*c1.shape[1]*4,c1.shape[0]*4),0).save(str(UT)+'/form-%s-%s-%s.png'%(gata,hus,vin))
            if show: print(res); continue
            wl=max(res,key=lambda r:r[1]); wm=max(res,key=lambda r:r[2]); fr=res[0]; 
            q=np.average([r[7] for r in res],weights=[r[6] for r in res]); q2=np.average([r[8] for r in res],weights=[r[6] for r in res])
            print('%-20s %s  tappar %.2f m2 vid %3d  for mycket %.2f vid %3d  ljus rakt fram %.2f  alla hall %.2f'%(name,h,wl[1],wl[0],wm[2],wm[0],fr[5],q2/q)); tot.append((name,h,wl[1],wl[0],wm[2],fr[5],q2/q))
    if tot:
        t=np.array([(r[2],r[4],r[5],r[6]) for r in tot]); print('ALLA',len(tot),'medel',t.mean(0).round(3),'median',np.median(t,0).round(3),'tappar over 0,5 m2:',sum(t[:,0]>.5))
