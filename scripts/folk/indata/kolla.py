"""Före och efter: dörrar, grupper, platser, Stone Gate, vagnarnas hjul, och om någon länk går genom en sak."""
from vag import ROT, HAR, ARB
import sys, json, math, re, collections, numpy as np
R=ROT+"/".rstrip("/"); sys.path[:0]=[R+"/scripts",R+"/scripts/terrain"]; sys.dont_write_bytecode=True
from pathlib import Path
import bake_navigation as B, door_props as D
plan=json.loads(B.PLAN_PATH.read_text()); g=B.Grid(plan); H=ARB+"/"
s=open(R+"/crates/cathedral-sim/src/round/cart_road.rs").read()
W={m[1]:[tuple(map(float,q)) for q in re.findall(r'\((-?[\d.]+), (-?[\d.]+)\)',m[2])] for m in re.finditer(r'const (\w+): &\[Bend\] = &\[(.*?)\];',s,re.S)}
def away(ring,p):
    b=1e9; S=[]
    for (ax,az),(bx,bz) in zip(ring,ring[1:]+ring[:1]):
        dx,dz=bx-ax,bz-az; t=max(0,min(1,((p[0]-ax)*dx+(p[1]-az)*dz)/(dx*dx+dz*dz))); b=min(b,math.hypot(p[0]-ax-t*dx,p[1]-az-t*dz)); S.append(dx*(p[1]-az)-dz*(p[0]-ax)>0)
    return 0 if all(S) or not any(S) else b
def load(k,terr):
    f=H+k+"/assets/world/"+("terraces/" if terr else ""); d=json.load(open(f+"navigation.json")); return d,np.unpackbits(np.frombuffer(open(f+"navigation.bin","rb").read(),np.uint8),count=g.w*g.h).reshape(g.h,g.w)>0
for terr in (False,True):
    (a,A),(b,Bb)=load("fore",terr),load("efter",terr); print("== klättrande" if terr else "== platt")
    da,db=({d["building"]:d["edge"] for d in x["doors"]} for x in (a,b)); print("dörrar",len(da),len(db),"andra kanter",[k for k in da if da[k]!=db.get(k)])
    ga,gb=([p for p in x["resident_places"]["patches"] if p["id"].startswith("rg_")] for x in (a,b)); print("grupper",len(ga),sum(len(p["spots"]) for p in ga),"->",len(gb),sum(len(p["spots"]) for p in gb)); 
    sa={tuple(s["xz"]) for p in ga for s in p["spots"]}; sb={tuple(s["xz"]) for p in gb for s in p["spots"]}; print("  borta",sorted(sa-sb),"nya",sorted(sb-sa))
    sa,sb=({s["id"]:tuple(s["xz"]) for p in x["resident_places"]["patches"] for s in p["spots"]} for x in (a,b)); print("boendeplatser",len(sa),len(sb),"kvar på samma ställe",sum(sb.get(k)==v for k,v in sa.items())); print("  nya",[k for k in sb if k not in sa][:12],"| Stone Gate",[ (k,v) for k,v in sb.items() if "gate_stone" in k])
    N=lambda x,k:{p["name"]:x["nodes"][p["node"]] for p in x[k]}
    for k in ("places","sites"): u,v=N(a,k),N(b,k); print(" ",k,"flyttade",[(n,u[n],v.get(n)) for n in u if v.get(n) is None or math.dist(u[n],v[n])>.01])
    gone=set(b["cleared_props"]); T=[t for t in D.things(Path(R),terr) if t[0] not in gone]; C=collections.defaultdict(list)
    for t in T:
        m=np.mean(t[1],0); C[int(m[0]//6),int(m[1]//6)].append(t)
    for nm,x in (("före",a),("efter",b)):
        thru=set(); least=9
        for p,q,_ in x["edges"]:
            P,Q=x["nodes"][p],x["nodes"][q]
            for u in np.linspace(0,1,max(2,int(math.dist(P,Q)*6))):
                c=(P[0]+(Q[0]-P[0])*u,P[1]+(Q[1]-P[1])*u); i,j=int(c[0]//6),int(c[1]//6)
                for e in (-1,0,1):
                    for f in (-1,0,1):
                        for t in C[i+e,j+f]:
                            w=away(t[1],c); least=min(least,w)
                            if w<.25: thru.add(t[0])
        print("  saker som en väg rör vid (kroppen 25 cm)",nm,len(thru),"närmast %.2f m"%least)
    print("stängt %.0f m2, öppnat %.0f m2"%((A&~Bb).sum()/16,(Bb&~A).sum()/16))
    for k,v in W.items():
        if k.startswith("TERRACED_")!=terr and not (terr and "TERRACED_"+k not in W): continue
        for t in T:
            m=np.mean(t[1],0); best=9
            for p,q in zip(v,v[1:]):
                L=math.dist(p,q)
                if L==0 or min(math.dist(m,p),math.dist(m,q))>L+4: continue
                ux,uz=(q[0]-p[0])/L,(q[1]-p[1])/L
                for i in range(int(L*8)+1):
                    for o in (-1.1,1.1): best=min(best,away(t[1],(p[0]+ux*i/8-uz*o,p[1]+uz*i/8+ux*o)))
            if best<.55: print("  hjul",k,t[0],"%.2f m"%best)
