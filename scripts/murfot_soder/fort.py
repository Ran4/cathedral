"""Snabb forhandsbild av en stracka vid muren: ingen Blender, inga baksidor, sol med skuggkarta. fort.py STRACKA UT "namn=x,z,yaw,pitch,fov[,hojd]" ... [-- afar]"""
from rot import HERE, IN, ROOT, TEX, UT
import sys, os, json, math, re
sys.dont_write_bytecode=True; ROOT=ROOT; sys.path[:0]=[ROOT+'/scripts/tally']
import numpy as np
from PIL import Image, ImageDraw, ImageFont
import streets, fronts
namn,ut=sys.argv[1:3]; vy=[a for a in sys.argv[3:] if '=' in a]; afar='afar' in sys.argv; stad=1 if 'platt' in sys.argv else 2
S=streets.STREETS[namn]; made=fronts.build(S); plan=json.load(open(ROOT+'/lore/places/ombreval_buildings.json'))
lin=lambda c: np.where(np.array(c)<=.04045,np.array(c)/12.92,((np.array(c)+.055)/1.055)**2.4)
def medel(f,t=(1,1,1)):
    try: return (lin(np.asarray(Image.open(f).convert('RGB').resize((32,32),1),float)/255)).mean((0,1))*np.array(t)
    except Exception as e: print('saknar',f,e); return np.array((.3,.25,.2))*np.array(t)
T=ROOT+'/assets/textures/ombreval_%s.png'; RAW=TEX+'/%s.png'
bas=dict(oak=medel(RAW%'coswald_oak',(.78,.82,.90)),stone=medel(T%'fieldstone',lin((.72,.69,.65))),cut=medel(RAW%'coswald_stone',(.62,.60,.57)),dark=np.array((.08,.07,.06)),plaster=medel(T%'plaster',lin((.86,.81,.70))),cloth=medel(T%'canvas',lin((.92,.90,.86))),sack=medel(RAW%'tally_sacking',(.95,.95,.95)),rope=medel(T%'linen',lin((.93,.92,.88))),iron=lin((.055,.06,.06)),tile=medel(RAW%'coswald_tile',(.46,.56,.66)),clay=np.array((.05,.05,.05)),glass=np.array((.044,.048,.052)),wall=medel(T%'limestone',(.62,.60,.57)),glow=np.array((1.,.7,.3)),hearth=np.array((.3,.2,.1)),paint=np.array((.5,.4,.3)))
if '--bas' in sys.argv: print({k:v.round(3).tolist() for k,v in bas.items()})
P,N,C,I=[],[],[],[]; n=0; tri=0
def till(p,nn,c,i):
    global n
    P.append(np.asarray(p,float)); N.append(np.asarray(nn,float)); C.append(np.asarray(c,float)); I.append(np.asarray(i,int)+n); n+=len(p)
lift=0
for m in made:
    if not m[1]&stad: continue
    d=m[-1]['far'] if afar else m[2]; h=m[0]; lyft=h.under['lift'] if stad==2 else 0.0
    for name,a in d.items():
        if not len(a['p']): continue
        q=a['p'].astype(float).copy(); q[:,0]+=S.middle[0]; q[:,2]+=S.middle[1]; q[:,1]+=lyft; till(q,a['n'],a['c'][:,:3]*bas[name],a['i']); tri+=len(a['i'])
form=n
g=[np.load(UT+'/mark-%s.npz'%k) for k in ('syd','vast','nord')]
def H(x,z):
    x,z=np.broadcast_arrays(np.asarray(x,float),np.asarray(z,float)); r=np.full(x.shape,np.nan)
    if stad==1: return np.zeros(x.shape)
    for a in g:
        u,v=(x-a['x0'])/a['step'],(z-a['z0'])/a['step']; h=a['h']; ok=(u>=0)&(v>=0)&(u<h.shape[0]-1)&(v<h.shape[1]-1)&np.isnan(r); i=np.clip(u.astype(int),0,h.shape[0]-2); j=np.clip(v.astype(int),0,h.shape[1]-2); f,e=u-i,v-j
        r=np.where(ok,(h[i,j]*(1-f)+h[i+1,j]*f)*(1-e)+(h[i,j+1]*(1-f)+h[i+1,j+1]*f)*e,r)
    return np.where(np.isnan(r),0,r)
V=[]
for a in vy:
    t,q=a.split('='); q=list(map(float,q.split(','))); V.append((t,*q[:5],q[5] if len(q)>5 else 1.56))
cx,cz=np.mean([v[1] for v in V]),np.mean([v[2] for v in V]); R=95
xs=np.arange(cx-R,cx+R+.1,1.0); zs=np.arange(cz-R,cz+R+.1,1.0); X,Z=np.meshgrid(xs,zs,indexing='ij'); Y=H(X,Z)-.02
gp=np.stack([X,Y,Z],-1).reshape(-1,3); nx,nz=len(xs),len(zs); id_=np.arange(nx*nz).reshape(nx,nz); q0,q1,q2,q3=id_[:-1,:-1].ravel(),id_[1:,:-1].ravel(),id_[1:,1:].ravel(),id_[:-1,1:].ravel()
rng=np.random.default_rng(3); col=np.tile(np.array((.135,.110,.078)),(nx*nz,1))*rng.uniform(.85,1.12,(nx*nz,1))
for r in plan['roads']:
    for u,v in zip(r['points'],r['points'][1:]):
        u,v=np.array(u,float),np.array(v,float); w=v-u; tt=np.clip(((gp[:,[0,2]]-u)@w)/(w@w),0,1); dd=np.linalg.norm(gp[:,[0,2]]-u-tt[:,None]*w,axis=1); k=dd<r['width_m']/2+.3; col[k]=np.array((.155,.145,.128))*rng.uniform(.8,1.15,(k.sum(),1))
gn=np.zeros_like(gp); gn[:,1]=1; till(gp,gn,col,np.concatenate([np.stack([q0,q2,q1],1),np.stack([q0,q3,q2],1)]))
def ruta(a,b,y0,y1,c,out):
    a,b=np.array(a,float),np.array(b,float); L=np.linalg.norm(b-a); m=max(1,int(L/2.2)); k=max(1,int((max(y1)-min(y0))/2.2)); s=np.linspace(0,1,m+1); t=np.linspace(0,1,k+1); xz=a+(b-a)*s[:,None]; ya=y0[0]+(y0[1]-y0[0])*s; yb=y1[0]+(y1[1]-y1[0])*s
    p=np.array([[(xz[i,0],ya[i]+(yb[i]-ya[i])*t[j],xz[i,1]) for j in range(k+1)] for i in range(m+1)]).reshape(-1,3); e=np.arange((m+1)*(k+1)).reshape(m+1,k+1); A,B_,C_,D=e[:-1,:-1].ravel(),e[1:,:-1].ravel(),e[1:,1:].ravel(),e[:-1,1:].ravel(); f=np.concatenate([np.stack([A,B_,C_],1),np.stack([A,C_,D],1)])
    G=np.cross(p[f[0,1]]-p[f[0,0]],p[f[0,2]]-p[f[0,0]]); f=f if G@np.array((out[0],0,out[1]))>0 else f[:,[0,2,1]]; till(p,np.tile((out[0],0,out[1]),(len(p),1)),np.tile(c,(len(p),1))*rng.uniform(.88,1.08,(len(p),1)),f)
W=np.array(plan['wall_polygon_xz'],float); mitt=W.mean(0); MUR=np.array((.27,.235,.185))
for a,b in zip(W,np.roll(W,-1,0)):
    L=np.linalg.norm(b-a); t=(b-a)/L; nn=np.array((-t[1],t[0])); nn=nn if nn@(mitt-a)>0 else -nn
    for s in np.arange(0,L,8.0):
        p,q=a+t*s+nn*1.6,a+t*min(s+8,L)+nn*1.6
        if np.linalg.norm((p+q)/2-(cx,cz))<R: ruta(p,q,(H(*p)-.5,H(*q)-.5),(H(*p)+14.2,H(*q)+14.2),MUR,nn)
    k=int(L//115)+1
    for j in range(0,k):
        c=a+(b-a)*j/k
        if np.linalg.norm(c-(cx,cz))<R and not any(np.linalg.norm(c-np.array(o))<22 for o in ((-24.5,357),(346.5,94.5),(10.5,-465.5),(-353.5,-94.5))):
            d=[c+np.array(o)*8.485 for o in ((1,0),(0,1),(-1,0),(0,-1))]
            for u,v in zip(d,d[1:]+d[:1]): o=(u+v)/2-c; ruta(u,v,(H(*u)-.5,H(*v)-.5),(H(*c)+19,H(*c)+19),MUR*.97,o/np.linalg.norm(o))
LIFT=dict(l.split('\t')[:2] for l in open(ROOT+'/src/city/foundations/houses.tsv').read().splitlines()[1:])
for b in plan['buildings']:
    p=np.array(b['polygon'],float); c=p.mean(0)
    if np.linalg.norm(c-(cx,cz))>R: continue
    y=float(LIFT.get(b['id'],0)) if stad==2 else 0; h=2.9*b['levels']+.4; fa={'plaster':(.36,.32,.24),'half_timber':(.30,.26,.20),'stone_timber':(.24,.22,.19),'fieldstone':(.17,.16,.145)}.get(b['material'],(.25,.23,.2))
    for u,v in zip(p,np.roll(p,-1,0)): o=(u+v)/2-c; ruta(u,v,(y-2,y-2),(y+h,y+h),np.array(fa),o/np.linalg.norm(o))
    lang=np.linalg.norm(p[1]-p[0])>np.linalg.norm(p[2]-p[1]); a,b_,c_,d=(p if lang else np.roll(p,-1,0)); r0,r1=(a+d)/2,(b_+c_)/2; hh=np.linalg.norm(a-d)*.42
    P3=lambda q,yy: (q[0],yy,q[1])
    for u,v,w,z in ((a,b_,r1,r0),(d,c_,r1,r0)):
        pp=np.array([P3(u,y+h),P3(v,y+h),P3(w,y+h+hh),P3(z,y+h+hh)]); nn=np.cross(pp[1]-pp[0],pp[3]-pp[0]); f=np.array([[0,1,2],[0,2,3]]); f=f if nn[1]>0 else f[:,[0,2,1]]; nn=nn if nn[1]>0 else -nn; till(pp,np.tile(nn/np.linalg.norm(nn),(4,1)),np.tile((.17,.10,.07),(4,1)),f)
    for u,v,w in ((a,d,r0),(b_,c_,r1)):
        pp=np.array([P3(u,y+h),P3(v,y+h),P3(w,y+h+hh)]); nn=np.cross(pp[1]-pp[0],pp[2]-pp[0]); o=np.array((w[0]-c[0],0,w[1]-c[1])); f=np.array([[0,1,2]]) if nn@o>0 else np.array([[0,2,1]]); till(pp,np.tile(o/np.linalg.norm(o),(3,1)),np.tile(fa,(3,1)),f)
P,N,C,I=map(np.concatenate,(P,N,C,I))
hour=float(os.environ.get('TIMME','10.5')); la,de=math.radians(48),math.radians(23.44); ha=(hour/24-.5)*2*math.pi; up=math.sin(la)*math.sin(de)+math.cos(la)*math.cos(de)*math.cos(ha); sol=np.array((-math.cos(de)*math.sin(ha),up,(math.sin(la)*up-math.sin(de))/math.cos(la))); sol/=np.linalg.norm(sol)
def raster(sx,sy,iz,F,B,Hh,cb):
    x=sx[F]; y=sy[F]; x0=np.floor(x.min(1)).clip(0,B-1).astype(int); x1=np.ceil(x.max(1)).clip(0,B-1).astype(int); y0=np.floor(y.min(1)).clip(0,Hh-1).astype(int); y1=np.ceil(y.max(1)).clip(0,Hh-1).astype(int)
    det=(y[:,1]-y[:,2])*(x[:,0]-x[:,2])+(x[:,2]-x[:,1])*(y[:,0]-y[:,2]); ok=(np.abs(det)>1e-9)&(x.max(1)>=0)&(x.min(1)<B)&(y.max(1)>=0)&(y.min(1)<Hh)
    for t in np.where(ok)[0]:
        a0,a1,b0,b1=x0[t],x1[t]+1,y0[t],y1[t]+1; gx=np.arange(a0,a1)+.5; gy=(np.arange(b0,b1)+.5)[:,None]; X_,Y_=x[t],y[t]; dt=det[t]
        w0=((Y_[1]-Y_[2])*(gx-X_[2])+(X_[2]-X_[1])*(gy-Y_[2]))/dt; w1=((Y_[2]-Y_[0])*(gx-X_[2])+(X_[0]-X_[2])*(gy-Y_[2]))/dt; w2=1-w0-w1; m=(w0>=-1e-6)&(w1>=-1e-6)&(w2>=-1e-6)
        if m.any(): cb(t,slice(b0,b1),slice(a0,a1),w0,w1,w2,m)
# skuggkarta
z=-sol; ax=np.cross(z,(0,1,0)); ax/=np.linalg.norm(ax); ay=np.cross(ax,z); K=1500; mm=form; c0=np.array((cx,H(cx,cz)+2,cz)); half=62.0
q=P-c0; SX,SY,SZ=(q@ax)/half*K/2+K/2,(q@ay)/half*K/2+K/2,q@z; sm=np.full((K,K),1e9); F=I
def cb(t,ys,xs_,w0,w1,w2,m):
    i=F[t]; d=w0*SZ[i[0]]+w1*SZ[i[1]]+w2*SZ[i[2]]; s=sm[ys,xs_]; k=m&(d<s); s[k]=d[k]
raster(SX,SY,None,F,K,K,cb)
def ljus(p,nn):
    q=p+nn*.05-c0; u,v,d=(q@ax)/half*K/2+K/2,(q@ay)/half*K/2+K/2,q@z; r=np.zeros(len(p))
    for a in (-.7,.7):
        for b in (-.7,.7):
            i,j=np.clip((v+a).astype(int),0,K-1),np.clip((u+b).astype(int),0,K-1); r+=d<sm[i,j]+.10
    return r/4
ex=float(os.environ.get('EXP','1.0')); tone=lambda b: np.clip((b*(b+.0245786)-.000090537)/(b*(.983729*b+.4329510)+.238081)*1.0,0,1)**(1/2.2)
bilder=[]
for t,x,zz,yaw,pitch,fov,ho in V:
    B,Hh=1280,720; oga=np.array((x,H(x,zz)+ho,zz)); ya,pi_=math.radians(yaw),math.radians(pitch); fram=np.array((-math.sin(ya)*math.cos(pi_),math.sin(pi_),-math.cos(ya)*math.cos(pi_))); ho_=np.cross(fram,(0,1,0)); ho_/=np.linalg.norm(ho_); upp=np.cross(ho_,fram); f=Hh/2/math.tan(math.radians(fov)/2)
    q=P-oga; X_,Y_,Z_=q@ho_,q@upp,q@fram; tr=P[I]; G=np.cross(tr[:,1]-tr[:,0],tr[:,2]-tr[:,0]); syn=((oga-tr[:,0])*G).sum(1)>0; nara=(Z_[I]>.12).all(1)
    # klipp grovt: stora trianglar som korsar planet delas en gang
    kors=syn&~nara&(Z_[I]>.12).any(1); F2=[I[syn&nara]]; PP,NN,CC=[P],[N],[C]; k0=len(P)
    for i in I[kors]:
        pts=[(P[j],N[j],C[j],Z_[j]) for j in i]; ut_=[]
        for a,b in zip(pts,pts[1:]+pts[:1]):
            if a[3]>.12: ut_.append(a)
            if (a[3]>.12)!=(b[3]>.12): s=(.121-a[3])/(b[3]-a[3]); ut_.append(tuple(a[w]+(b[w]-a[w])*s for w in range(4)))
        if len(ut_)>=3: PP.append(np.array([u[0] for u in ut_])); NN.append(np.array([u[1] for u in ut_])); CC.append(np.array([u[2] for u in ut_])); F2.append(np.array([[k0,k0+j,k0+j+1] for j in range(1,len(ut_)-1)])); k0+=len(ut_)
    P2,N2,C2,F=np.concatenate(PP),np.concatenate(NN),np.concatenate(CC),np.concatenate(F2); q=P2-oga; X_,Y_,Z_=q@ho_,q@upp,np.maximum(q@fram,.1); sx,sy=B/2+f*X_/Z_,Hh/2-f*Y_/Z_; dj=np.full((Hh,B),1e9); idb=np.full((Hh,B),-1); wb=np.zeros((Hh,B,3))
    def cb(t_,ys,xs_,w0,w1,w2,m):
        i=F[t_]; a,b,c=w0/Z_[i[0]],w1/Z_[i[1]],w2/Z_[i[2]]; s=a+b+c; d=1/s; k=m&(d<dj[ys,xs_]); dj[ys,xs_][k]=d[k]; idb[ys,xs_][k]=t_; wb[ys,xs_][k]=np.stack([a*d,b*d,c*d],-1)[k]
    raster(sx,sy,None,F,B,Hh,cb)
    k=idb>=0; i=F[idb[k]]; w=wb[k][:,:,None]; pp=(P2[i]*w).sum(1); nn=(N2[i]*w).sum(1); nn/=np.maximum(np.linalg.norm(nn,axis=1,keepdims=True),1e-9); cc=(C2[i]*w).sum(1); lj=ljus(pp,nn); him=np.clip(nn[:,1]*.5+.5,0,1)
    L=cc*(.62+.62*him)[:,None]*np.array((.97,1.06,1.28))+cc*(np.clip(nn@sol,0,1)*lj*3.3)[:,None]*np.array((1.03,.91,.73)); dis=np.exp(-dj[k]/420)[:,None]; L=L*dis+np.array((.42,.52,.66))*(1-dis)
    im=np.zeros((Hh,B,3)); im[~k]=np.array((.36,.52,.78)); im[k]=L; im=Image.fromarray(np.uint8(np.clip(tone(im*ex),0,1)*255)); d=ImageDraw.Draw(im); d.rectangle([0,0,9+11*len(t),24],fill=(0,0,0)); d.text((6,4),t,fill=(255,255,255),font=ImageFont.load_default(15)); bilder.append(im)
kol=2 if len(bilder)>1 else 1; rad=math.ceil(len(bilder)/kol); ark=Image.new('RGB',(kol*1280+(kol-1)*8,rad*728),'white')
for i,b in enumerate(bilder): ark.paste(b,((i%kol)*1288,(i//kol)*728))
ark.save(ut,quality=90); print(namn,'trianglar',tri,'afar' if afar else '','->',ut,ark.size)
