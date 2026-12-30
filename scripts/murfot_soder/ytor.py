"""Oppna ytor enligt 1211: raknar hornen, provar dem mot gatornas band och mot varandra, och skriver raderna. ytor.py [UTFIL]"""
from rot import HERE, IN, ROOT, TEX, UT
import sys, json
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import wallfoot as w
def ruta(e,u,d):
    c,way,_,into=w.side_of(e); return [c+way*a+into*(1.6+b) for a,b in ((u[0],d[0]),(u[1],d[0]),(u[1],d[1]),(u[0],d[1]))]
def rund(e,at,r,n=14):
    c,way,_,into=w.side_of(e); m=c+way*at[0]+into*(1.6+at[1]); return [m+r*np.array((np.cos(t),np.sin(t))) for t in np.linspace(0,2*np.pi,n+1)[:-1]]
plan=json.load(open(ROOT+'/lore/places/ombreval_buildings.json')); B=[]
laid=json.loads('''[[4,[[301,318.5],[254.6,325.3],[228.6,327.5],[214.6,328.3],[200.6,331.5],[180.6,333.9],[156.6,334.5],[143.6,334.9],[128.6,332.7]]],[3.4,[[128.6,332.7],[116.6,329.2],[104.6,329.2],[92.6,333.5]]],[4,[[92.6,333.5],[12.6,333.9]]],[3.4,[[12.6,333.9],[6.6,329.2],[-6.4,329.2],[-13.4,333]]],[4,[[-13.4,333],[-37.4,333.5],[-93.4,333.7]]],[2,[[-93.4,333.7],[-103.4,331.3],[-108.9,329.5],[-114.4,329.9],[-118.4,332.9],[-125.4,334.1]]],[4,[[-125.4,334.1],[-147.4,333.3],[-177.4,330.5],[-212.4,326.5],[-273,318.5]]]]''')
for r in plan['roads']:
    if r['id']!='west_inner_wall': B+=[(r['id'],np.array(a,float),np.array(b,float),r['width_m']/2) for a,b in zip(r['points'],r['points'][1:])]
for wd,pts in laid: B+=[('west_inner_wall (gator)',np.array(a,float),np.array(b,float),wd/2) for a,b in zip(pts,pts[1:])]
def seg(P,a,b):
    e=b-a; t=np.clip((P-a)@e/(e@e),0,1); return np.hypot(*(P-a-t[:,None]*e).T)
def till(e,u,d):
    """En ruta fran muren till d, eller till 5 cm fore gatans band om det kommer forst."""
    c,way,_,into=w.side_of(e); ut=[]
    for a in u:
        m=d
        while min(seg((c+way*a+into*(1.6+m))[None],p,q)[0]-h for _,p,q,h in B)<.05: m-=.01
        ut.append(m)
    return [c+way*u[0]+into*1.6,c+way*u[1]+into*1.6,c+way*u[1]+into*(1.6+ut[1]),c+way*u[0]+into*(1.6+ut[0])]
Y=[('first three leases','garden',till(0,(36.8,74.0),13.35)),
   ('second three leases','garden',till(0,(92.3,129.5),12.95)),
   ('bell-ringer','garden',ruta(6,(417.8,425.9),(7.1,10.0))),
   ('garden by the stair','garden',ruta(6,(610.8,625.4),(0.0,8.3))),
   ('old Stone House','earth',ruta(5,(39.0,54.8),(0.0,14.1))),
   ('room for loads','earth',ruta(5,(59.0,89.6),(0.0,7.3))),
   ('byre','trodden',ruta(5,(251.0,263.6),(0.0,6.9))),
   ('wood behind a fence','earth',ruta(5,(376.0,391.6),(0.0,7.1))),
   ('bark mill','trodden',rund(4,(250.2,17.2),5.2)),
   ('saddles','trodden',ruta(6,(345.1,362.7),(6.5,9.8))),
   ('brushwood of a baker','earth',ruta(6,(240.8,250.0),(7.1,12.6))),
   ('casks of a baker','earth',ruta(6,(256.2,265.9),(7.1,12.7)))]
def inne(p,r):
    r=np.array(r); a=r; b=np.roll(r,-1,0); v=(b[:,0]-a[:,0])*(p[1]-a[:,1])-(b[:,1]-a[:,1])*(p[0]-a[:,0]); return (v>0).all() or (v<0).all()
def prov(r): # punkter var 0,2 m langs kanten
    r=np.array(r); return np.concatenate([a+(b-a)*np.linspace(0,1,max(2,int(np.hypot(*(b-a))/.2)))[:,None] for a,b in zip(r,np.roll(r,-1,0))])
ut=['# wickmarket']; fel=0
for i,(name,ground,r) in enumerate(Y):
    P=prov(r); best=min(((seg(P,a,b).min()-h,rid) for rid,a,b,h in B),key=lambda x:x[0]); far9=min((seg(np.array(r).mean(0)[None],a,b)[0]-h for _,a,b,h in B))
    # ett band som gar tvars igenom ytan
    mitt=any(inne(a+(b-a)*t,r) for _,a,b,h in B for t in np.linspace(0,1,400))
    over=[n for j,(n,_,q) in enumerate(Y) if j!=i and (any(inne(p,q) for p in P))]
    bad=best[0]<0 or mitt or over; fel+=bool(bad)
    print('%-22s %-8s narmast bandets kant %5.2f m (%s) mitten %.1f'%(name,ground,best[0],best[1],far9),'PA GATAN' if best[0]<0 or mitt else '',over or '')
    ut.append('\t'.join((name,'wickmarket','both',ground,' '.join('%.2f,%.2f'%tuple(p) for p in r))))
print('fel',fel)
if len(sys.argv)>1: open(sys.argv[1],'w').write('\n'.join(ut)+'\n')
print('\n'.join(ut))
