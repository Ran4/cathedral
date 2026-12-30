"""Provet what_stands_on_the_street_is_in_nobodys_way i Python, for vagg-strackorna. gang.py [STRACKA...]"""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, json, collections
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
from fronts import LEVEL,TERRACES
names=sys.argv[1:] or [s.name for s in streets.NORTH_WALL]
KANT=dict(x.split('=') for x in open(HERE+'/indata/kant.txt').read().split())
def ringd(P,r):
    A=r; B=np.roll(r,-1,0); best=np.full(len(P),99.); ar=np.sum(A[:,0]*B[:,1]-B[:,0]*A[:,1]); s=1 if ar>0 else -1; ins=np.ones(len(P),bool)
    for a,b in zip(A,B):
        e=b-a; L2=e@e
        if L2<1e-12: continue
        t=np.clip(((P-a)@e)/L2,0,1); best=np.minimum(best,np.hypot(*(P-a-t[:,None]*e).T)); ins&=s*(e[0]*(P[:,1]-a[1])-e[1]*(P[:,0]-a[0]))>=0
    best[ins]=0; return best
def seg(a,b):
    n=max(1,int(np.ceil(np.hypot(*(b-a))/.2))); return a+(b-a)*np.linspace(0,1,n+1)[:,None]
for city,f in ((TERRACES,'terraces/navigation.json'),(LEVEL,'navigation.json')):
    N=json.load(open(ROOT+'/assets/world/'+f)); n=np.array(N['nodes'],float); E=N['edges']; ij=np.array([(a,b) for a,b,_ in E]); hw=np.array([x[2] for x in E],float)
    P=[];need=[];who=[]
    lo=np.minimum(n[ij[:,0]],n[ij[:,1]]); hi=np.maximum(n[ij[:,0]],n[ij[:,1]])
    todo=[]
    for name in names:
        st=streets.STREETS[name]
        for h,cities,*_,more in fronts.build(st):
            if cities&city: todo+=[(name,np.array(t[3:],float).reshape(-1,2)+np.array(st.middle),t[2]) for t in more.get('told',()) if t[0]=='thing']
    allr=np.concatenate([r for _,r,_ in todo]); L,H=allr.min(0)-6,allr.max(0)+6
    m=((lo<H)&(hi>L)).all(1)
    for k in np.flatnonzero(m):
        q=seg(n[ij[k,0]],n[ij[k,1]]); P.append(q); need+=[.7*max(hw[k]-.35,0)+.35]*len(q); who+=['gang b%.2f'%hw[k]]*len(q)
    for p in N['resident_places']['patches']:
        S=np.array([s['xz'] for s in p['spots']],float)
        if not ((S.min(0)<H)&(S.max(0)>L)).all(): continue
        for s in S:
            P.append(s[None]); need+=[.4]; who+=['plats '+p['id']]; q=seg(S[0],s); P.append(q); need+=[.36]*len(q); who+=['i plats '+p['id']]*len(q)
        for key in ('graph_path','home_path'):
            path=np.array(p.get(key) or [],float)
            for a,b in zip(path,path[1:]): q=seg(a,b); P.append(q); need+=[.36]*len(q); who+=[key+' '+p['id']]*len(q)
    P=np.concatenate(P); need=np.array(need); bad=0; cnt=collections.Counter()
    for name,r,high in todo:
        near=(np.abs(P-r.mean(0))<14).all(1)
        if not near.any(): continue
        d=ringd(P[near],r); lack=need[near]-d
        if lack.max()>0:
            k=int(np.argmax(lack)); q=P[near][k]; bad+=1; cnt[name]+=1
            c,way,_,into=w.side_of(int(KANT[name])); mid=r.mean(0)
            print('terr' if city==TERRACES else 'platt',name,'hinder u%.1f d%.1f h%.1f'%((mid-c)@way,(mid-c)@into-1.6,high),'| fritt %.2f av %.2f'%(d[k],need[near][k]),'vid u%.1f d%.1f'%((q-c)@way,(q-c)@into-1.6),np.array(who)[near][k],'antal',int((lack>0).sum()))
    print('STAD','klattrande' if city==TERRACES else 'platt','hinder',len(todo),'i vagen',bad,dict(cnt))
