"""Trianglar per del i en stracka: delar.py STRACKA"""
from rot import HERE, IN, ROOT, TEX, UT
import sys; sys.dont_write_bytecode=True; sys.path[:0]=[ROOT+'/scripts/tally']
import collections, inspect
import wallfoot, wallfoot_south as w, fronts, streets, approach
T=collections.Counter(); N=collections.Counter(); djup=[0]
def tri(k): return sum(len(b.i) for b in k.batches.values())
def om(n,f):
    def g(k,*a,**m):
        if not hasattr(k,'batches') or any(getattr(x,'afar',False) for x in a if x is not None and hasattr(x,'afar')): return f(k,*a,**m)
        t=tri(k); r=f(k,*a,**m); T[n]+=tri(k)-t; N[n]+=1; return r
    return g
for mod in (wallfoot,w,approach):
    for n,f in list(vars(mod).items()):
        if inspect.isfunction(f) and f.__module__ in ('wallfoot','wallfoot_south','approach','wares') and next(iter(inspect.signature(f).parameters),'')=='k': setattr(mod,n,om(n,f))
wallfoot.ROOFS={n:(om(n,f),t) for n,(f,t) in wallfoot.ROOFS.items()}; w.ROOFS=wallfoot.ROOFS
wallfoot.KINDS={n:om('kind '+n,f) for n,f in wallfoot.KINDS.items()}
g=sys.argv[1]; fronts.build(streets.STREETS[g])
i=len(next(iter(T)) and '')
for n,t in T.most_common(28): print(n,N[n],t)
