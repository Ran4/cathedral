from vag import ROT, HAR, ARB
import json, numpy as np
from pathlib import Path
R=Path(ROT+""); plan={q["id"]:q for q in json.load(open(R/"lore/places/ombreval_buildings.json"))["buildings"]}
def load(p):
    g=json.load(open(p/"navigation.json"))["grid"]; return g,np.unpackbits(np.frombuffer((p/"navigation.bin").read_bytes(),np.uint8))[:g["w"]*g["h"]].reshape(g["h"],g["w"])
g,A=load(Path(ARB+"/fore/assets/world")); _,B=load(R/"assets/world")
for h,q in plan.items():
    P=np.array(q["polygon"],dtype=np.float32).astype(float); lo,hi=P.min(0),P.max(0); x0,x1=(int((v-g["x0"])/.25) for v in (lo[0],hi[0])); z0,z1=(int((v-g["z0"])/.25) for v in (lo[1],hi[1]))
    X,Z=np.meshgrid(np.arange(max(x0,0),min(x1+1,g["w"])),np.arange(max(z0,0),min(z1+1,g["h"]))); x,z=g["x0"]+(X+.5)*.25,g["z0"]+(Z+.5)*.25; In=np.zeros(X.shape,bool)
    for p,r in zip(P,np.roll(P,-1,0)):
        with np.errstate(all="ignore"): In^=((p[1]>z)!=(r[1]>z))&(x<(r[0]-p[0])*(z-p[1])/(r[1]-p[1])+p[0])
    a,b=(int((M[Z,X]>0)[In].sum()) for M in (A,B))
    if a or b: print(h,q.get("use"),q.get("name"),a,b,"" if a==b else "ÄNDRAT")
