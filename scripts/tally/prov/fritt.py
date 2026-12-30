"""Gar man in genom grinden och runt? Och hur smalt blir det mellan hinder och hus. Stadens hus och hinder i kartans matt."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys,json; sys.path[:0]=[str(TALLY),str(PROV)]; sys.dont_write_bytecode=True
import numpy as np, fronts, streets, parish
from packlas import ROOT
from PIL import Image, ImageDraw
st=streets.STREETS['parish_close']; M=np.array(st.middle)
plan=json.loads((ROOT/'lore/places/ombreval_buildings.json').read_text())['buildings']
hus=[np.array(b['polygon'],float) for b in plan if np.hypot(*(np.mean(b['polygon'],0)-M))<75]
made=[m for m in fronts.build(st) if m[2]]
def touches(at,ring,half=.352):
    r=np.array(ring); d=np.roll(r,-1,0)-r; ways=list(np.stack([-d[:,1],d[:,0]],1))+[np.array((1.,0)),np.array((0.,1))]
    return all((lambda u,re:u.min()<re and u.max()>-re)((r-at)@w,half*np.abs(w).sum()) for w in ways)
def dist(P,ring):
    r=np.array(ring); a,b=r,np.roll(r,-1,0); out=np.full(len(P),1e9); ins=np.zeros(len(P),bool)
    for p,q in zip(a,b):
        d=q-p; t=np.clip(((P-p)@d)/(d@d),0,1); out=np.minimum(out,np.hypot(*(P-p-d*t[:,None]).T))
        with np.errstate(divide='ignore',invalid='ignore'): c=((p[1]>P[:,1])!=(q[1]>P[:,1]))&(P[:,0]<(q[0]-p[0])*(P[:,1]-p[1])/(q[1]-p[1])+p[0])
        ins^=c
    return np.where(ins,0,out)
walls=[[tuple(map(float,q.split(','))) for q in row.split('\t')] for row in (ROOT/'crates/cathedral-sim/src/terrain/walls.tsv').read_text().splitlines()[1:]]
for city in (1,2):
    rings=[np.array(t[3:]).reshape(-1,2)+M for h,c,m,*_,more in made if c&city for t in more['told'] if t[0]=='thing']
    ways=[[(218.75,-243.25),(224.0,-247.5),(236.75,-246.3),(237.35,-249.75)],[(238.2,-256.0),(237.35,-249.75),(236.4,-244.0),(239.4,-239.6),(239.7,-231.0)],[(240.5,-253.5),(243.4,-249.0),(244.2,-229.5)],[(228.0,-258.5),(215.4,-254.6),(210.2,-241.0),(206.2,-224.0),(203.6,-203.0)]]
    bad=[(round(float(p[0]),1),round(float(p[1]),1)) for w in ways for a,b in zip(w,w[1:]) for p in np.array(a)+(np.array(b)-a)*np.linspace(0,1,101)[:,None] if any(touches(p,r) for r in rings)]
    print('stad',city,'hinder',len(rings),'stopp pa vagen',bad[:5],'kontroll',any(touches(np.array((240.6,-248.0)),r) for r in rings),any(touches(np.array((233.0,-250.8)),r) for r in rings))
    S=.25; xs,zs=np.arange(180,275,S),np.arange(-295,-170,S); X,Z=np.meshgrid(xs,zs,indexing='ij'); P=np.stack([X.ravel(),Z.ravel()],1)
    d=np.min([dist(P,r) for r in rings+hus],0)
    if city==2:
        for w in walls:
            w=np.array(w)
            if np.hypot(*(w.mean(0)-M))<60:
                for a,b in zip(w,w[1:]):
                    e=b-a; t=np.clip(((P-a)@e)/(e@e),0,1); d=np.minimum(d,np.maximum(np.hypot(*(P-a-e*t[:,None]).T)-.3,0))
    D=d.reshape(X.shape)
    if city==2:
        im=np.clip(D/4*255,0,255).astype(np.uint8); I=Image.fromarray(np.stack([im,im,im],-1)[::-1,::-1].copy()).resize((len(zs)*3,len(xs)*3),0); I.save(str(UT)+'/fritt.png')
    # smalaste stallet pa nagra strackor: storsta fria radie langs basta vag = max-min
    import heapq
    def smal(a,b):
        ia,ib=[(int((q[0]-180)/S),int((q[1]+295)/S)) for q in (a,b)]; best={ia:D[ia]}; Q=[(-D[ia],ia)]
        while Q:
            v,c=heapq.heappop(Q); v=-v
            if c==ib: return 2*v,c
            if v<best.get(c,-1): continue
            for dx,dz in ((1,0),(-1,0),(0,1),(0,-1)):
                n=(c[0]+dx,c[1]+dz)
                if 0<=n[0]<D.shape[0] and 0<=n[1]<D.shape[1]:
                    w=min(v,D[n])
                    if w>best.get(n,-1): best[n]=w; heapq.heappush(Q,(-w,n))
    def tvar(at): return 2*D[int((at[0]-180)/S),int((at[1]+295)/S)]
    def bredd(a,b):
        # fri bredd tvars en linje a-b: langsta fria biten
        t=np.linspace(0,1,400); q=np.array(a)+(np.array(b)-a)*t[:,None]; f=np.array([D[int((x-180)/S),int((z+295)/S)]>.13 for x,z in q]); run=best=0
        for v in f: run=run+1 if v else 0; best=max(best,run)
        return best/400*np.hypot(*(np.array(b)-a))
    for n,a,b in (('grinden',(235.0,-249.4),(239.7,-250.1)),('korsningen, mur till f0293',(238.5,-249),(245,-262)),('vagen soder om korsningen, mur till f0290',(229,-251),(230.5,-267)),('mur till f0405',(217.5,-247),(207,-251)),('skjul till i0399',(212,-210),(198,-211)),('skjul till i0280',(212,-221),(194,-224)),('remsan till f0405',(214,-269.5),(212,-256)),('remsan till f0290',(220.5,-265.6),(226.2,-268.0)),('remsan till f0407',(212.5,-269.3),(204.5,-269.8)),('kupmuren till terrassmuren',(241.5,-231.5),(248,-231.5)),('skjulets vastra ande till vastra muren',(208.2,-205),(208.4,-198))): print('  %-42s %.1f m'%(n,bredd(a,b)))
