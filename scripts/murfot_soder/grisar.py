"""Grisens vag till omb_i0520 i platta staden mot mina hinder (route.rs: approach + dorren)."""
from rot import HERE, IN, ROOT, TEX, UT
import json, numpy as np
N=json.load(open(ROOT+'/assets/world/navigation.json')); n=np.array(N['nodes'],float)
d=[x for k in ('doors','homes','buildings') for x in (N.get(k) or []) if 'omb_i0520' in json.dumps(x)]
print([k for k in N], str(d)[:300])
def hitta(o,key,ut,vag=''):
    if isinstance(o,dict):
        for k,v in o.items():
            if k==key: ut.append((vag,v))
            hitta(v,key,ut,vag+'/'+str(k))
    elif isinstance(o,list):
        for i,v in enumerate(o):
            if isinstance(v,dict) and key in [str(x) for x in v.values()]: ut.append((vag,v))
            if isinstance(v,(dict,list)) and len(o)<5000: hitta(v,key,ut,vag+'[]')
ut=[]; hitta({k:v for k,v in N.items() if k not in('nodes','edges','resident_places')},'omb_i0520',ut); print(str(ut)[:400])
node=None
for _,v in ut:
    if isinstance(v,int): node=v
    elif isinstance(v,dict): node=v.get('node',v.get('index',node))
way=[(-339.85,29.4),(-339.88,35.10)]
if node is not None: way.append(tuple(n[node])); print('dorr',n[node])
# alla noder inom 14 m fran forsta punkten: dit kan vagen ga fran gatan
nara=[tuple(p) for p in n if np.hypot(p[0]-way[0][0],p[1]-way[0][1])<14]
def seg(P,a,b):
    a,b=np.array(a),np.array(b); e=b-a; t=np.clip((P-a)@e/max(e@e,1e-9),0,1); return np.hypot(*(P-a-t[:,None]*e).T).min()
R=[]
for rad in open(IN+'/hinder-55-soder-form.tsv').read().splitlines()[1:]:
    namn,stad,h,horn=rad.split('\t')
    if stad=='klattrande' or namn not in('wall_barrow','wall_loads','wall_yarn'): continue
    r=np.array([list(map(float,p.split(','))) for p in horn.split()]); R.append((namn,np.concatenate([x+(y-x)*np.linspace(0,1,12)[:,None] for x,y in zip(r,np.roll(r,-1,0))])))
for a,b in zip(way,way[1:]): m=min((seg(P,a,b),k,P.mean(0).round(1).tolist()) for k,P in R); print('ben',a,'->',b,'narmaste hinder %.2f m'%m[0],m[1:])
for p in nara: m=min((seg(P,p,way[0]),k,P.mean(0).round(1).tolist()) for k,P in R); print('fran nod',np.round(p,1).tolist(),'narmaste %.2f m'%m[0],m[1:])
