"""Snabb forhandsvisning utan Blender: ritar kyrkans gard med platta farger. snabbvy.py UT namn=x,z,yaw,pitch,vinkel[,hojd] ... [--stad 1|2] [--utan]"""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys, json, time; sys.path[:0]=[str(PROV),str(TALLY)]; sys.dont_write_bytecode=True
from packlas import ROOT, lifts
import numpy as np
from math import *
from PIL import Image
args=sys.argv[1:]; stad=2; utan=False
if '--stad' in args: i=args.index('--stad'); stad=int(args[i+1]); del args[i:i+2]
if '--utan' in args: args.remove('--utan'); utan=True
ut=args.pop(0)
from former import ALB, mean, lin
W,H=1120,630
sun=np.array((-cos(radians(23.44))*sin((12/24-.5)*2*pi),0,0)); up=sin(radians(48))*sin(radians(23.44))+cos(radians(48))*cos(radians(23.44)); sun=np.array((0,up,-sqrt(1-up*up)))
def sunlight(hour):
    lat,decl,h=radians(48),radians(23.44),(hour/24-.5)*2*pi; u=sin(lat)*sin(decl)+cos(lat)*cos(decl)*cos(h)
    return np.array((-cos(decl)*sin(h),max(u,-.15),(sin(lat)*u-sin(decl))/cos(lat)))
g=np.load(TALLY/'indata/hojder_klattrande_ost.npz'); gh=g['h']
def ground(x,z):
    if stad==1: return np.zeros(np.broadcast(x,z).shape)
    u=np.clip((np.asarray(x,float)-170)/.5,0,gh.shape[0]-1.01); v=np.clip((np.asarray(z,float)+330)/.5,0,gh.shape[1]-1.01); i,j=u.astype(int),v.astype(int); a,b=u-i,v-j
    return (gh[i,j]*(1-a)+gh[i+1,j]*a)*(1-b)+(gh[i,j+1]*(1-a)+gh[i+1,j+1]*a)*b
P=[];I=[];C=[];n0=0
def add(p,i,c):
    global n0
    P.append(p); C.append(np.broadcast_to(c,(len(p),3)).astype(float)); I.append(np.asarray(i)+n0); n0+=len(p)
xs,zs=np.arange(172,328,1.),np.arange(-326,-164,1.); X,Z=np.meshgrid(xs,zs,indexing='ij'); k=np.arange(X.size).reshape(X.shape)
plan=json.loads((ROOT/'lore/places/ombreval_buildings.json').read_text()); L=lifts()
road=np.zeros(X.size,bool)
for r in plan['roads']:
    q=np.array(r['points'],float)
    for a,b in zip(q,q[1:]):
        w=b-a; t=np.clip(((X-a[0])*w[0]+(Z-a[1])*w[1])/(w@w),0,1); road|=(np.hypot(X-a[0]-w[0]*t,Z-a[1]-w[1]*t)<r['width_m']/2).ravel()
col=np.where(road[:,None],(.20,.18,.15),(.17,.145,.10))*(1+.12*np.sin(X*2.1+np.sin(Z*1.7)*2).ravel()[:,None]*np.cos(Z*2.3).ravel()[:,None])
a,b,c,d=k[:-1,:-1].ravel(),k[1:,:-1].ravel(),k[1:,1:].ravel(),k[:-1,1:].ravel()
add(np.stack([X.ravel(),ground(X,Z).ravel(),Z.ravel()],1),np.concatenate([np.stack([a,d,c],1),np.stack([a,c,b],1)]),col)
WASH=dict(half_timber=(.30,.26,.19),plaster=(.36,.32,.25),fieldstone=(.112,.098,.080),stone_timber=(.24,.21,.16),limestone=(.4,.37,.3))
for b_ in plan['buildings']:
    q=np.array(b_['polygon'],float); m=q.mean(0)
    if abs(m[0]-245)>85 or abs(m[1]+240)>85: continue
    lo=0. if stad==1 else L.get(b_['id'],0.); e=b_['levels']*3.15+.45
    if len(q)!=4: continue
    if 'church' in b_['id']: e=10.5
    s0,s1=np.linalg.norm(q[1]-q[0]),np.linalg.norm(q[2]-q[1]); rise=min(max(min(s0,s1)*.32+.65,1.25),4.2)
    base=np.array(WASH.get(b_['material'],(.25,.22,.18)))
    for i in range(4):
        x,y=q[i],q[(i+1)%4]
        for y0,y1,cc in ((-2,3.0,np.array((.112,.098,.080))),(3.0,e,base)):
            add(np.array([(x[0],lo+y0,x[1]),(y[0],lo+y0,y[1]),(y[0],lo+y1,y[1]),(x[0],lo+y1,x[1])]),[(0,1,2),(0,2,3)],cc)
        w=np.linalg.norm(y-x); nn=int(w//2.6); dr=(y-x)/w; o=np.array((dr[1],-dr[0])); o=o if o@(x-m)>0 else -o
        for f in range(b_['levels']):
            for t in range(nn):
                c_=x+dr*(w*(t+.5)/nn)+o*.04; h_=lo+f*3.15+1.2; add(np.array([(*(c_+dr*s)[:1],h_+v,(c_+dr*s)[1]) for s,v in ((-.4,0),(.4,0),(.4,1.1),(-.4,1.1))]),[(0,1,2),(0,2,3)],(.03,.03,.035))
    # sadeltak langs langsidan
    if s0>=s1: r0,r1=(q[1]+q[2])/2,(q[3]+q[0])/2; F=[(q[0],q[1],r0,r1),(q[2],q[3],r1,r0)]; G=[(q[1],q[2],r0),(q[3],q[0],r1)]
    else: r0,r1=(q[0]+q[1])/2,(q[2]+q[3])/2; F=[(q[1],q[2],r1,r0),(q[3],q[0],r0,r1)]; G=[(q[0],q[1],r0),(q[2],q[3],r1)]
    for x,y,u,v in F: add(np.array([(x[0],lo+e,x[1]),(y[0],lo+e,y[1]),(u[0],lo+e+rise,u[1]),(v[0],lo+e+rise,v[1])]),[(0,1,2),(0,2,3)],(.13,.075,.05))
    for x,y,u in G: add(np.array([(x[0],lo+e,x[1]),(y[0],lo+e,y[1]),(u[0],lo+e+rise,u[1])]),[(0,1,2)],base)
n_env=len(P); back=len(np.concatenate(I))
if not utan:
    import fronts,streets
    import os
    far='--far' in args
    if far: args.remove('--far')
    for street,(h,cities,m,*_,more) in ((streets.STREETS[g],x) for g in os.environ.get('GATA','parish_close').split(',') for x in fronts.build(streets.STREETS[g])):
        if not cities&stad: continue
        for name,a in (more['far'] if far else m).items():
            add(a['p'].astype(float)+(street.middle[0],0. if stad==1 else h.under['lift'],street.middle[1]),a['i'].astype(int),np.minimum(a['c'][:,:3],4)*np.array(ALB[name]))
P,I,C=np.concatenate(P),np.concatenate(I),np.concatenate(C)
T=P[I]; Nn=np.cross(T[:,1]-T[:,0],T[:,2]-T[:,0]); ln=np.linalg.norm(Nn,axis=1); ok=ln>1e-9; T,Nn,CT=T[ok],Nn[ok]/ln[ok][:,None],C[I][ok].mean(1); env=np.arange(len(I))[ok]<back
S=sunlight(13.5)
def curve(x):
    a=np.array([[.59719,.35458,.04823],[.076,.90834,.01566],[.0284,.13383,.83777]]); c=np.array([[1.60475,-.53108,-.07367],[-.10208,1.10813,-.00605],[-.00327,-.07276,1.07602]]); v=x@a.T
    v=np.clip((v*(v+.0245786)-.000090537)/(v*(.983729*v+.432951)+.238081)@c.T,0,1); return np.where(v<=.0031308,12.92*v,1.055*v**(1/2.4)-.055)
for spec in args:
    name,v=spec.split('='); x,z,yaw,pitch,ang,*hi=map(float,v.split(',')); y=float(ground(x,z))+(hi[0] if hi else 1.6); eye=np.array((x,y,z))
    a,b=radians(yaw),radians(pitch); fw=np.array((-sin(a)*cos(b),sin(b),-cos(a)*cos(b))); rt=np.array((cos(a),0,-sin(a))); up_=np.cross(rt,fw); f=H/2/tan(radians(ang)/2)
    Q=T-eye; zc=Q@fw; xc=Q@rt; yc=Q@up_; vis=(zc.min(1)>.15); 
    # nara stora ytor: dela bort bara det som ar bakom
    face=(np.einsum('ij,ij->i',Nn,Q[:,0])<0)|env; vis&=face
    sx=W/2+f*xc/np.maximum(zc,.15); sy=H/2-f*yc/np.maximum(zc,.15); vis&=(sx.max(1)>0)&(sx.min(1)<W)&(sy.max(1)>0)&(sy.min(1)<H)
    nn=np.where((np.einsum('ij,ij->i',Nn,Q[:,0])>0)[:,None],-Nn,Nn); lit=CT*(np.array((.97,1.06,1.28))*(.62+.38*np.clip(nn[:,1:2],-1,1))+np.array((1.03,.91,.73))*2.4*np.clip(nn@S,0,None)[:,None])
    Zb=np.full((H,W),1e9); img=np.tile(np.array((.32,.45,.55)),(H,W,1))
    order=np.nonzero(vis)[0]; order=order[np.argsort(zc[order].min(1))]
    for t in order:
        X0,X1=max(int(sx[t].min()),0),min(int(sx[t].max())+1,W-1); Y0,Y1=max(int(sy[t].min()),0),min(int(sy[t].max())+1,H-1)
        if X1<X0 or Y1<Y0: continue
        (ax,bx,cx),(ay,by,cy)=sx[t],sy[t]; den=(by-cy)*(ax-cx)+(cx-bx)*(ay-cy)
        if abs(den)<1e-9: continue
        gx=np.arange(X0,X1+1)+.5; gy=(np.arange(Y0,Y1+1)+.5)[:,None]
        l0=((by-cy)*(gx-cx)+(cx-bx)*(gy-cy))/den; l1=((cy-ay)*(gx-cx)+(ax-cx)*(gy-cy))/den; l2=1-l0-l1
        inn=(l0>=0)&(l1>=0)&(l2>=0)
        if not inn.any(): continue
        zz=1/(l0/zc[t,0]+l1/zc[t,1]+l2/zc[t,2]); sub=Zb[Y0:Y1+1,X0:X1+1]; m_=inn&(zz<sub); sub[m_]=zz[m_]; img[Y0:Y1+1,X0:X1+1][m_]=lit[t]
    fog=1-np.exp(-np.minimum(Zb,400)/420); img=img*(1-fog[...,None])+np.array((.32,.45,.55))*fog[...,None]
    Image.fromarray((255*curve(img)).astype(np.uint8)).save(str(UT)+'/%s-%s.png'%(ut,name)); print('ritad',name,len(order),flush=True)
