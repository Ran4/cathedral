import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import json, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
R=Path(ROOT)
P=json.loads((R/'lore/places/ombreval_buildings.json').read_text())
N=json.loads((R/'assets/world/terraces/navigation.json').read_text())
C=json.loads((R/'assets/world/collision_footprints.json').read_text())['footprints']
RING=np.array(P['wall_polygon_xz'],float)
nodes=np.array(N['nodes'],float); edges=N['edges']
H=P['buildings']
if __name__=='__main__':
    for r in P['roads']:
        q=np.array(r['points'],float)
        if (q[:,0]>215).any() or (q[:,1]<-380).any(): print(r['id'],r['width_m'],r['tier'],np.round(q,1).tolist())
    print([ (s.get('id'),s.get('name'),s.get('polygon') or s.get('center') or list(s)) for s in P['sites'] if 1][:30])
    print([f for f in P['fixtures']][:3])
    print(P['named_place_index'][:2])
    D=[]
    for e in (0,1,2,3):
        a,b=RING[e],RING[(e+1)%len(RING)]; L=np.hypot(*(b-a)); d=(b-a)/L; n=np.array((-d[1],d[0]));
        if n@(RING.mean(0)-a)<0: n=-n
        segs=[]
        for h in H:
            p=np.array(h['polygon'],float); q=np.roll(p,-1,0); segs+= [(h['id'],x,y) for x,y in zip(p,q)]
        for u in np.arange(0,L,10):
            o=a+d*u; best=(99,'')
            for i,x,y in segs:
                M=np.array([n,-(y-x)]).T
                if abs(np.linalg.det(M))<1e-9: continue
                t,s=np.linalg.solve(M,x-o)
                if 0<=s<=1 and 2<t<best[0]: best=(t,i)
            D.append((e,u,o,best))
            print(e,int(u),np.round(o).tolist(),round(best[0]-1.6,1),best[1])
