"""Spegel av src/city/fronts/tests.rs m.fl.: laser packen (FRONTS04) och raknar samma regler. uv run ... spegel.py [gata ...]"""
import json, sys, numpy as np
from collections import defaultdict
W=str(__import__('pathlib').Path(__file__).resolve().parents[2])+'/'
L={l.split('\t')[0]:float(l.split('\t')[1]) for l in open(W+'src/city/foundations/houses.tsv').read().splitlines()[1:]}
plan={b['id']:b for b in json.load(open(W+'lore/places/ombreval_buildings.json'))['buildings']}
RULES=dict(across_masons=(10.0,2.0,8.0,7.0),across_kiln=(10.0,2.0,8.0,7.0),across_moulds=(10.0,2.0,8.0,7.0),across_river_gates=(10.0,2.0,8.0,7.0),across_loads=(10.0,2.0,8.0,7.0),across_sacks=(10.0,2.0,8.0,7.0),across_bark=(10.0,2.0,8.0,7.0),west_field=(10.0,2.0,8.0,7.0),cut_by_the_green=(10.0,2.0,8.0,7.0),way_to_ilvane=(10.0,2.0,8.0,7.0),north_cross_2=(3.75,1.4,2.4,1.5),river_west_lane=(6.0,1.6,2.6,3.2),reed_route=(3.45,1.2,2.1,1.3),the_cut=(11.7,5.0,8.5,7.5),east_cut_to_bell=(4.2,1.6,2.6,1.8),harne_road=(4.95,1.8,3.0,2.1),east_residential_1=(3.6,1.2,2.2,1.5),cut_to_shambles=(11.7,5.0,8.5,7.5),crookneck=(3.8,1.3,2.3,1.7),bellfounder_spur=(4.2,1.8,2.7,1.8),maren_to_bell=(3.95,1.4,2.4,1.7),wick_north=(4.0,1.3,2.4,1.7),west_residential_1=(4.0,1.3,2.4,1.7),west_residential_2=(4.0,1.3,2.4,1.7))
CUTS=('the_cut','cut_to_shambles')
def load(name):
    data=open(W+f'assets/places/{name}.bin','rb').read(); pos=[8]
    assert data[:8]==b'FRONTS04',(name,data[:8])
    def take(kind,*shape):
        a=np.frombuffer(data,kind,int(np.prod(shape)),pos[0]).reshape(shape); pos[0]+=a.nbytes; return a
    head=take('<f4',5); F=[]
    def batch():
        n=take('S8',1)[0].decode(); a,m=map(int,take('<u4',2)); p=take('<f4',a,3).astype(float); nn=take('i1',a,4)[:,:3]/127; take('i1',a,4); take('<f4',a,2); c=take('u1',a,4); i=take('<u4',m//3,3); return n,(p,nn,c,i)
    for _ in range(int(take('<u4',1)[0])):
        a,b=(x.decode() for x in take('S16',2)); e,st,ci,kind,nb,nf,cv,pa,te,so=map(int,take('<u4',10)); mx,mz,ox,oz=map(float,take('<f4',4))
        f=dict(id=a,other=b,edge=e,st=st,c=ci,kind=kind,m=np.array((mx,mz)),out=np.array((ox,oz)),on=np.array((-oz,ox)),cov=take('<f4',cv,4),panes=take('<f4',pa,6),tents=take('<f4',te,7),sto=take('<f4',so,5))
        f['B']=dict(batch() for _ in range(nb)); f['S']=dict(batch() for _ in range(nf)); F.append(f)
    assert pos[0]==len(data); return head,F
def world(f,p,mid): return p[:,[0,2]]+mid
def uvd(f,p,mid): q=world(f,p,mid)-f['m']; return q@f['on'],q@f['out']
import re
BR=float(re.search(r'^BRIGHT\s*=\s*([\d.]+)',open(W+'scripts/tally/pack.py').read(),re.M).group(1))
for name in sys.argv[1:] or RULES:
    head,F=load(name); mid=head[:2].astype(float); walls,carts,banks,loads=RULES[name]
    print('=====',name,head,'stycken',len(F),'hus',len({f['id'] for f in F}),'sorter',[sum(f['kind']==k for f in F) for k in range(4)],'stracka',sorted({f['st'] for f in F}))
    P={}
    for n,f in enumerate(F): f['p']=np.concatenate([b[0] for b in f['B'].values()]); f['u'],f['d']=uvd(f,f['p'],mid)
    g=np.load(W+'scripts/maren/ut/mark-'+name+'.npz'); H=g['h']; X0,Z0,S=float(g['x0']),float(g['z0']),float(g['step'])
    def ground(q,city):
        if city==1: return np.where(np.abs(q[:,0]+213.5)>5,.25,0.) if name in CUTS else np.zeros(len(q))
        i=np.clip(np.round((q[:,0]-X0)/S).astype(int),0,H.shape[0]-1); j=np.clip(np.round((q[:,1]-Z0)/S).astype(int),0,H.shape[1]-1); return H[i,j]+(np.where(np.abs(q[:,0]+213.5)>5,.25,0.) if name in CUTS else 0)
    for city,cn in ((1,'platt'),(2,'klattrande')):
        free=[9e9]*4; who=[None]*4
        for f in F:
            if not f['c']&city or f['kind'] in(3,4): continue
            lift=0 if city==1 else L[f['id']]; away=np.abs(f['d']-walls); ok=away<=walls-.165; v=f['p'][:,1]+lift-ground(world(f,f['p'],mid),city)
            k_=np.where(away<carts,2,np.where(away<banks,3,0)) if f['kind']==2 else np.where(away<loads,1,0)
            for k in range(4):
                m=ok&(k_==k)
                if m.any() and v[m].min()<free[k]: free[k]=round(float(v[m].min()),3); who[k]=f['id'][-4:]
        print(cn,'fritt',free,who)
    rows=[[],[]]; two=0; bright=0
    for f in F:
        s=int(F[0]['out']@f['out']<-0.3)
        if f['id'] not in rows[s]: rows[s].append(f['id'])
    G={f['id']:len(f['tents']) for f in F if f['kind']==0}
    print('rader',[len(r) for r in rows],'tva gavlar',sum(v==2 for v in G.values()),'fler',[k for k,v in G.items() if v not in(1,2)])
    for f in F:
        if f['kind']!=0: continue
        q=np.array(plan[f['id']]['polygon'],float); e=[np.linalg.norm(q[k]-q[k-1]) for k in range(4)]; a,b=q[f['edge']],q[(f['edge']+1)%4]
        assert np.linalg.norm((a+b)/2-f['m'])<.001 and abs((b-a)/np.linalg.norm(b-a)@f['out'])<.001 and f['c']==3
        if G[f['id']]==2 and not np.linalg.norm(b-a)>10.3: print('SMAL MED TVA',f['id'])
        eave=plan[f['id']]['levels']*3.15+.45; rise=min(max(min(e[1],e[2])*.32+.65,1.25),4.2)
        for which in ('B','S'):
            t=[f[which][n][0][:,1].max() for n in ('plaster','tile') if n in f[which]]
            if t and max(t)>eave+rise+.35: print('HOG',which,f['id'],round(max(t),2),round(eave+rise+.35,2))
        ft=[min(s[2] for s in f['sto'] if s[0]==r[0]) for r in f['sto']]
        if ft and max(ft)-min(ft)>.5: print('OLIKA FOT',f['id'],min(ft),max(ft))
    near=0; O=[f for f in F if f['kind'] in(0,1)]
    for f in O:
        a0,a1=f['u'].min(),f['u'].max()
        for o in O:
            if o['id']==f['id'] or f['out']@o['out']<.99 or abs((o['m']-f['m'])@f['out'])>1.5: continue
            q=(np.array(plan[o['id']]['polygon'])-f['m'])@f['on']; w=(world(o,o['p'],mid)-f['m'])@f['on']
            if not (a1<q.min()+.005 or q.max()<a0+.005): print('I HUSET',f['id'],f['kind'],f['c'],o['id'],round(min(a1-q.min(),q.max()-a0),3))
            if not (a1<w.min()+.005 or w.max()<a0+.005): print('I FRONTEN',f['id'],f['kind'],f['c'],o['id'],o['kind'],o['c'],round(min(a1-w.min(),w.max()-a0),3))
            near+=max(w.min()-a1,a0-w.max())<.5
    print('grannar',near)
    def covers(f,u,y,d):
        n=0
        for m_ in ('plaster','dark'):
            if m_ not in f['B']: continue
            p,_,_,i=f['B'][m_]; U,D=uvd(f,p,mid); T=np.stack([U[i],p[i,1],D[i]],-1); T=T[(np.abs(T[:,:,2]-d)<=.3).all(1)]
            s=[(T[:,(k+1)%3,0]-T[:,k,0])*(y-T[:,k,1])-(T[:,(k+1)%3,1]-T[:,k,1])*(u-T[:,k,0]) for k in range(3)]
            n+=int(((s[0]>0)&(s[1]>0)&(s[2]>0)|(s[0]<0)&(s[1]<0)&(s[2]<0)).sum())
        return n
    panes=beside=inwall=fnd=old=0
    for f in F:
        if not len(f['panes']): continue
        p,nn,_,i=f['B']['oak']; U,D=uvd(f,p,mid); y=p[:,1]; T=i[(np.ptp(y[i],axis=1)<.001)&(nn[i[:,0],1]<-.99)]; T=T[np.ptp(U[T],axis=1)>.5]
        for u,foot,w,h,d,room in f['panes']:
            if not (foot>3 and w>.4 and h>.5): print('RUTA',f['id'],u,foot,w,h)
            if d<=0: inwall+=1; continue
            if not .4<room<=d: print('RUM',f['id'],round(float(u),2),round(float(d),3),round(float(room),2))
            panes+=1; c=covers(f,u,foot+h/2,d); beside+=covers(f,u+w/2+.1,foot+h/2,d)>0
            if c: print('TACKT FONSTER',f['id'],round(float(u),2),round(float(foot),2),round(float(d),2),c)
            yy=y[T[:,0]]; q=T[(yy>=foot-1.2)&(yy<foot)]; at=(u,d-.15)
            s=[(U[q[:,(k+1)%3]]-U[q[:,k]])*(at[1]-D[q[:,k]])-(D[q[:,(k+1)%3]]-D[q[:,k]])*(at[0]-U[q[:,k]]) for k in range(3)]
            hit=((s[0]>=0)&(s[1]>=0)&(s[2]>=0))|((s[0]<=0)&(s[1]<=0)&(s[2]<=0))
            if hit.any():
                b=y[q[hit][:,0]].min(); fnd+=1; old+=foot-.75<b
                if not foot-.5>b: print('GOLV UNDER BRADOR',f['id'],round(float(foot-.5),3),round(float(b),3))
    print('rutor',panes,'vagg bredvid',beside,'i vaggen',inwall,'brador',fnd,'forr under',old,'vaningar',sum(len(f['sto']) for f in F))
    met=al=0
    for f in F:
        if f['kind']!=0 or 'tile' not in f['B']: continue
        p=f['B']['tile'][0]; q=world(f,p,mid); top=np.full(len(p),-9e9)
        for o in F:
            if not o['c']&1: continue
            uu=(q-o['m'])@o['on']; dd=(q-o['m'])@o['out']
            for a,b,r,n0,fr,hi,sl in o['tents']: top=np.maximum(top,np.where((uu>=a)&(uu<=b)&(dd>=n0)&(dd<=fr),hi-sl*np.abs(uu-r),-9e9))
        ok=top>-1e9; al+=ok.sum(); dd=p[ok,1]-top[ok]; met+=(np.abs(dd)<.6).sum()
        if dd.max()>.6: print('OVER REGNET',f['id'],round(dd.max(),2))
    print('regn',met,al,round(met/al,2))
    joists=brown=0
    for f in F:
        below=None; places=[]
        for a,b,lo,hi,o in f['sto']:
            before=below[4] if below is not None and tuple(below[:2])==(a,b) else 0
            if o-before>.05: places.append(((a+b)/2,lo-.1,before+.02))
            below=(a,b,lo,hi,o)
        if f['kind']==0 and not len(f['sto']): places+=[(t[2],plan[f['id']]['levels']*3.15+.45-.1,.02) for t in f['tents'] if t[6]>0]
        joists+=len(places)
        if places:
            p,_,c,i=f['B']['dark']; U,D=uvd(f,p,mid)
            for u,y,d in places:
                T=np.stack([U[i],p[i,1],D[i]],-1); near=(np.abs(T[:,:,2]-d)<=.03).all(1); T=T[near]; cc=c[i][near]
                s=[(T[:,(k+1)%3,0]-T[:,k,0])*(y-T[:,k,1])-(T[:,(k+1)%3,1]-T[:,k,1])*(u-T[:,k,0]) for k in range(3)]
                hit=((s[0]>0)&(s[1]>0)&(s[2]>0))|((s[0]<0)&(s[1]<0)&(s[2]<0))
                if hit.sum()!=1 or (cc[hit][:,:,0].astype(float)/255*BR>=.05).any(): print('BJALKLAG FEL',f['id'],round(float(u),2),round(float(y),2),int(hit.sum()))
        if 'dark' in f['B']:
            p,_,c,i=f['B']['dark']; T=p[i]; sz=np.ptp(T,axis=1); blk=(c[i][:,:,:3]*8/255<.1).all((1,2)) if False else (c[i][:,:,:3].astype(float)/255*BR<.1).all((1,2))
            hit=(sz[:,1]>=.2)&(sz[:,1]<.3)&(np.hypot(sz[:,0],sz[:,2])>.6)&blk
            n=len(np.unique(i[hit])); brown+=n if f['c']&1 else 0
            if n and f['kind']!=0: print('BRUNT I',f['id'],f['kind'],f['c'],n)
    print('bjalklag',joists,'bruna horn',brown,'grans',4*joists,8*joists)
    for city in (1,2):
        M=defaultdict(list)
        for f in F:
            if f['c']&city:
                lift=0 if city==1 else L[f['id']]
                for w in 'BS':
                    for n,b in f[w].items(): M[(w,f['st'],n)].append((b[0]+(0,lift,0),*b[1:]))
        t={'B':0,'S':0}; sh=co=0
        for (w,st,n),parts in sorted(M.items()):
            turned=cnt=0
            for p,nn,c,i in parts:
                a,b_,c_=p[i[:,0]],p[i[:,1]],p[i[:,2]]; turned+=int((np.einsum('ij,ij->i',np.cross(b_-a,c_-a),nn[i].sum(1))<=0).sum()); cnt+=len(i); co+=len(p) if w=='B' else 0
            if turned*500>cnt: print('VANDA',city,w,st,n,turned,cnt)
            t[w]+=cnt; sh+=cnt if w=='B' and n in('oak','plaster','tile','cloth','sack') else 0
        print('stad',city,'nat',len(M),'nara',sum(k[0]=='B' for k in M),'trianglar',t,'horn',co,'skugga',sh)
        names=sorted(M); prev=names if city==1 else prev
        if city==2 and names!=prev: print('OLIKA NAMN',set(names)^set(prev))
        for st in sorted({k[1] for k in M if k[0]=='S'}):
            z={w:np.concatenate([p[0] for k,v in M.items() if k[0]==w and k[1]==st for p in v]) for w in 'BS'}
            lo={w:z[w].min(0) for w in z}; hi={w:z[w].max(0) for w in z}
            if (lo['S']<lo['B']-.3).any() or (hi['S']>hi['B']+.3).any() or ((hi['S']-lo['S'])<.8*(hi['B']-lo['B'])).any(): print('FEL STORLEK',city,st,lo,hi)
            r=(hi['B']-lo['B']).max()/2; print('  stracka',st,'halv langd',round(r,1),'byts fran',head[4]-4, '' if head[4]-4>r+30 else 'FOR NARA')
    # hur manga som sitter sent om ingen ar hemma
    n=0
    for r in rows:
        dark=0
        for h in reversed(r):
            front=any(f['id']==h and len(f['panes']) and (f['panes'][:,4]>0).any() for f in F if f['kind']==0) or any(f['id']==h and len(f['panes']) for f in F)
            dark+=G[h]
            if dark<3 or not front: continue
            dark=0; n+=1
    print('ingen hemma: sena',n)

    # Ur granskningen 2026-12-30: ingen rad utan fonster, ingen ruta strax utanfor vaggen.
    for f in F:
        if f['kind']==0:
            win=[p for p in f['panes'] if p[5]>=0]; print('  FONSTER PER VAGG',f['id'],f['edge'],len(win),'verkstad',sum(p[5]<0 for p in f['panes']),'NARA VAGGEN' if any(0<p[4]<.13 for p in f['panes']) else '')
