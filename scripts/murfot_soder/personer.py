from rot import HERE, IN, ROOT, TEX, UT
import sys, json
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import wallfoot as w
plan=json.load(open(ROOT+'/lore/places/ombreval_buildings.json')); H={b['id']:np.array(b['polygon'],float) for b in plan['buildings']}
R=[]
for rad in open(IN+'/hinder-55-soder-form.tsv').read().splitlines()[1:]:
    namn,stad,h,horn=rad.split('\t')
    if stad=='platt': continue
    r=np.array([list(map(float,p.split(','))) for p in horn.split()]); R.append((namn,float(h),r))
def seg(P,a,b):
    e=b-a; t=np.clip((P-a)@e/(e@e),0,1); return np.hypot(*(P-a-t[:,None]*e).T)
def kant(r,n=15): return np.concatenate([x+(y-x)*np.linspace(0,1,n)[:,None] for x,y in zip(r,np.roll(r,-1,0))])
for h in ('omb_i0520','omb_i0007','omb_i0263','omb_i0261','omb_i0016'):
    q=H[h]; print('==',h,q.round(1).tolist())
    for e in range(len(q)):
        a,b=q[e],q[(e+1)%len(q)]; m=sorted((seg(kant(r),a,b).min(),n,r.mean(0).round(1).tolist()) for n,_,r in R)[:3]
        print('  vagg',e,'mitt',((a+b)/2).round(1).tolist(),'langd %.1f'%np.hypot(*(b-a)),'narmast',[('%.2f'%x[0],x[1],x[2]) for x in m])
def inne(p,r):
    a=r; b=np.roll(r,-1,0); v=(b[:,0]-a[:,0])*(p[1]-a[:,1])-(b[:,1]-a[:,1])*(p[0]-a[:,0]); return (v>0).all() or (v<0).all()
import glob
R0=R
print('== rollistan: alla som borjar dagen inom 1,2 m fran ett hinder (0 = inne i det)')
antal=0
for stad in ('klattrande','platt'):
    R=[]
    for rad in open(IN+'/hinder-55-soder-form.tsv').read().splitlines()[1:]:
        namn,s,h,horn=rad.split('\t')
        if s!=stad: continue
        R.append((namn,float(h),np.array([list(map(float,p.split(','))) for p in horn.split()])))
    n=0
    for f in glob.glob(ROOT+'/lore/characters/*/*.json'):
        d=json.load(open(f)); p=d.get('spawn_location')
        if not isinstance(p,dict): continue
        n+=1; p=np.array((p['x'],p['z']),float)
        m=sorted((0.0 if inne(p,r) else min(seg(p[None],a,b)[0] for a,b in zip(r,np.roll(r,-1,0))),k,r.mean(0).round(1).tolist()) for k,_,r in R)[0]
        if m[0]<1.2: print(stad,f.split('/')[-1][:5],d['name'],p.tolist(),'%.2f m'%m[0],m[1],m[2]); antal+=m[0]<.35
    print(stad,'personer',n)
print('under 0,35:',antal)
