"""Taken for regnet: raknar tents per stracka och stad, provar som the_yards_leave_their_houses_as_they_are, och jamfor med hornen av formen."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, json
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets
allt={1:[],2:[]}; rows=[]
for st in streets.NORTH_WALL:
    for h,cities,meshes,_,_,tents,*_ in fronts.build(st):
        mid=np.array(h.middle); A,O=h.side.along[[0,2]],h.side.out[[0,2]]
        far=max(float(np.hypot(m['p'][:,0],m['p'][:,2]).max()) for m in meshes.values() if len(m['p'])) if meshes else 0
        for city in (1,2):
            if cities&city:
                allt[city]+=[(st.name,mid,A,O,t) for t in tents]
                print(st.name,'stad',city,'tak',len(tents),'langst fran mitten %.1f'%far)
def over(city,p):
    best=None
    for n,mid,A,O,(a,b,_,c,d,high,_) in allt[city]:
        x,y=(p-mid)@A,(p-mid)@O
        if a<=x<=b and c<=y<=d: best=high if best is None else max(best,high)
    return best
bad=0
for city in (1,2):
    for n,mid,A,O,(a,b,_,c,d,high,_) in allt[city]:
        x=(a+b)/2; q=over(city,mid+A*x+O*(d-.3)); r=over(city,mid+A*x+O*(d+1.5))
        if q is None or abs(q-high)>.01 or r is not None: bad+=1; print('FEL',city,n,round(x,1),q,high,r)
print('tak',len(allt[1]),len(allt[2]),'fel',bad)
