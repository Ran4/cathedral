"""Kan spelaren ga in: BFS med spelarens kvadrat (touches) fran gatan till ett mal, i bada stader. Skriver vagen i kartans matt."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
_os.makedirs(HERE + '/ut', exist_ok=True)
import sys, json, collections
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
KANT=dict(x.split('=') for x in open(HERE+'/indata/kant.txt').read().split())
# ingang.py [MALFIL]: indata/mal.json, eller en annan. HALF är halva kroppens bredd.
MAL=json.load(open(sys.argv[1] if len(sys.argv)>1 else HERE+'/indata/mal.json'))
HALF=float(_os.environ.get('HALF','.352'))
def hits(P,ring):
    ring=np.asarray(ring); e=np.roll(ring,-1,0)-ring; ways=[(-y,x) for x,y in e]+[(1,0),(0,1)]; ok=np.ones(len(P),bool)
    for v in ways:
        v=np.array(v,float); reach=HALF*(abs(v[0])+abs(v[1])); a=(ring@v); q=P@v; ok&=((a.min()-q)<reach)&((a.max()-q)>-reach)
    return ok
ways=[]
for name,start,goals in MAL:
    st=streets.STREETS[name]; c,way,_,into=w.side_of(int(KANT[name]))
    xy=lambda u,d: c+way*u+into*(1.6+d)
    for city in (1,2):
        rings=[np.array(t[3:],float).reshape(-1,2)+np.array(st.middle) for h,cities,*_,more in fronts.build(st) if cities&city for t in more.get('told',()) if t[0]=='thing']
        U=np.arange(min(start[0],*(g[0] for g in goals))-12,max(start[0],*(g[0] for g in goals))+12,.12); D=np.arange(.4,start[1]+1.5,.12)
        G=np.array([[xy(u,d) for d in D] for u in U]); P=G.reshape(-1,2); full=np.zeros(len(P),bool)
        for r in rings:
            near=(np.abs(P-r.mean(0))<np.ptp(r,0)/2+.6).all(1)
            if near.any(): full[near]|=hits(P[near],r)
        full=full.reshape(len(U),len(D)); cell=lambda u,d:(int(np.argmin(abs(U-u))),int(np.argmin(abs(D-d))))
        s=cell(*start); came={s:None}; q=collections.deque([s])
        assert not full[s],(name,'start')
        while q:
            i,j=q.popleft()
            for a,b in ((1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)):
                n=(i+a,j+b)
                if 0<=n[0]<len(U) and 0<=n[1]<len(D) and n not in came and not full[n] and not full[i,n[1]] and not full[n[0],j]: came[n]=(i,j); q.append(n)
        free=(~full).sum(); shut=(~full).sum()-len(came)
        for g in goals:
            t=cell(*g); ok=t in came
            line=''
            if ok:
                path=[t]
                while came[path[-1]]: path.append(came[path[-1]])
                pts=[np.array((round(float(x),1),round(float(z),1))) for x,z in (G[i,j] for i,j in path[::-1])]
                def clear(a,b):
                    n=max(2,int(np.hypot(*(b-a))/.05)+1); Q=a+(b-a)*np.linspace(0,1,n)[:,None]; return not any(hits(Q,r).any() for r in rings)
                out=[0]; 
                while out[-1]<len(pts)-1:
                    k=len(pts)-1
                    while k>out[-1]+1 and not clear(pts[out[-1]],pts[k]): k-=1
                    out.append(k)
                line=[pts[k].tolist() for k in out]
                if city==2: ways.append((name,line))
            print(name,city,'mal',g,'nadd' if ok else ('UPPTAGET' if full[t] else 'STANGT'),line)
        print('   stangda rutor %.1f m2'%(shut*.0144), [tuple(np.round((U[i],D[j]),1).tolist()) for i,j in np.argwhere(~full) if (i,j) not in came][::max(1,shut//6)][:7] if shut else '')
json.dump(ways,open(HERE+'/ut/ingangar.json','w'))
