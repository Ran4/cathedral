from vag import ROT, HAR, ARB
import sys, json, math, re, numpy as np
R=ROT+"/".rstrip("/"); sys.path[:0]=[R+"/scripts",R+"/scripts/terrain"]; sys.dont_write_bytecode=True
from pathlib import Path
import bake_navigation as B, door_props as D
plan=json.loads(B.PLAN_PATH.read_text()); g=B.Grid(plan); s=open(R+"/src/city/missing_hen.rs").read(); DO=re.findall(r'"(\w+)"',s[s.index("const DOORS"):s.index("];",s.index("const DOORS"))])
def walk(o,w=""):
    if isinstance(o,dict):
        k=[q for q in o if q in("x","z","x_m","z_m")]
        if len(k)==2: yield w,float(o[k[0]]),float(o[k[1]])
        for q,v in o.items(): yield from walk(v,w+"."+q)
    elif isinstance(o,list):
        if len(o)==3 and all(isinstance(v,(int,float)) for v in o): yield w,o[0],o[2]
        else:
            for i,v in enumerate(o): yield from walk(v,w+f"[{i}]")
SEED=list(walk(json.load(open(R+"/assets/world/seed.json")))); print("punkter i seed.json",len(SEED),SEED[:2])
for terr in (False,True):
    f=lambda k:ARB+"/"+k+"/assets/world/"+("terraces/" if terr else "")
    A,b=(np.unpackbits(np.frombuffer(open(f(k)+"navigation.bin","rb").read(),np.uint8),count=g.w*g.h).reshape(g.h,g.w)>0 for k in ("fore","efter"))
    T={n:np.array(r) for n,r in D.things(Path(R),terr)}; C=[r.mean(0) for r in T.values()]
    print("== klättrande" if terr else "== platt","| rollistans start stängd:",[(w[-60:],x,z) for w,x,z in SEED if g.in_bounds(*g.cell(x,z)) and A[g.cell(x,z)] and not b[g.cell(x,z)]])
    SB=B.Surface(g,b); SA=B.Surface(g,A); worst=[]
    for d in DO:
        c=T[d+".0"].mean(0) if d+".0" in T else None
        if c is None: print("saknas",d); continue
        e=T[d+".0"]; m=T[d+".0"]; n=(m[2]-m[1]); n=n/np.hypot(*n); opt=[0,0]
        for i,(S,past) in enumerate(((SA,0),(SB,1.2))):
            for L in (3.,2.5):
                for st in range(-7,8):
                    a=math.radians(15*st); w=np.array([n[0]*math.cos(a)-n[1]*math.sin(a),n[0]*math.sin(a)+n[1]*math.cos(a)]); to=c+w*L; fr=c+w*past
                    if any(0<math.dist(q,c)<4 and D.math.dist(q,c+w*L*max(0,min(1,(q-c)@w/L)))<.8 for q in C): continue
                    opt[i]+=all(S.walkable_point(*(fr+(to-fr)*u)) for u in np.linspace(0,1,24))
        worst.append((opt[1],opt[0],d))
    print("hönans vägar (efter, före):",sorted(worst)[:8])
