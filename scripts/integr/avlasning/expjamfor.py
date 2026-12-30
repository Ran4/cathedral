import json,sys,collections
a,b=[json.load(open(p)) for p in sys.argv[1:3]]
print(type(a).__name__, list(a)[:6] if isinstance(a,dict) else a[:1])
def rader(d):
    if isinstance(d,list): return d
    k=max((k for k in d if isinstance(d[k],list)),key=lambda k:len(d[k])); return d[k]
A,B=[collections.Counter(json.dumps(r,sort_keys=True) for r in rader(d)) for d in (a,b)]
bort=list((A-B).elements()); nya=list((B-A).elements()); print('förut',sum(A.values()),'nu',sum(B.values()),'nya',len(nya),'borta',len(bort))
for r in bort[:8]: print('BORTA',r[:200])
def mitt(r):
    t=[]; 
    def g(x):
        if isinstance(x,list) and len(x)==2 and all(isinstance(v,(int,float)) for v in x): t.append(x)
        elif isinstance(x,list): [g(v) for v in x]
        elif isinstance(x,dict): [g(v) for v in x.values()]
    g(json.loads(r)); return (sum(p[0] for p in t)/len(t),sum(p[1] for p in t)/len(t)) if t else None
c=collections.Counter()
for r in nya:
    m=mitt(r); c['väster (x 140-215, z 270-335)' if m and 140<m[0]<215 and 270<m[1]<335 else 'nordost (x 200-250, z -275--190)' if m and 200<m[0]<250 and -275<m[1]<-190 else 'annat '+str(m)]+=1
print(c); print(nya[0][:300])
