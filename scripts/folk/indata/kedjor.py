"""Följ kedjan från Lanthorn, grisarnas väg och vägen över Fabric Way i fore och efter."""
from vag import ROT, HAR, ARB
import json, math, sys, numpy as np
R=ROT+"/".rstrip("/"); E=ARB+""; sys.path[:0]=[R+"/scripts"]; sys.dont_write_bytecode=True
import nav_links as L, heapq
props={p["name"]:p["ring"] for p in json.load(open(R+"/assets/world/door_props.json"))["props"]}
def sd(p,a,b):
    dx,dz=b[0]-a[0],b[1]-a[1]; t=max(0,min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dz)/((dx*dx+dz*dz) or 1))); return math.dist(p,(a[0]+t*dx,a[1]+t*dz))
def touch(way,cl): return sorted((round(min(sd(c,u,v) for c in ring for u,v in zip(way,way[1:])),2),n,"borta" if n in cl else "") for n,ring in props.items() if min(sd(c,u,v) for c in ring for u,v in zip(way,way[1:]))<.55)
def route(d,s,g):
    N=d["nodes"]; near=L.Links(N,d["edges"]).near; far={s:0.}; came={}; h=[(0.,s)]
    while h:
        c,n=heapq.heappop(h)
        if n==g: break
        if c>far[n]: continue
        for m,r in near[n].items():
            if c+r<far.get(m,1e9): far[m]=c+r; came[m]=n; heapq.heappush(h,(c+r,m))
    w=[g]
    while w[-1]!=s: w.append(came[w[-1]])
    return far[g],[N[n] for n in reversed(w)]
def corners(w):
    out=[w[0]]
    for a,b,c in zip(w,w[1:],w[2:]):
        if abs((b[0]-a[0])*(c[1]-b[1])-(b[1]-a[1])*(c[0]-b[0]))>1e-3: out.append(b)
    return [[round(v,2) for v in p] for p in out+[w[-1]]]
for t in ("","terraces/"):
    print("==",t or "platt")
    for k in ("fore","efter"):
        d=json.load(open(f"{E}/{k}/assets/world/{t}navigation.json")); N=d["nodes"]; cl=set(json.load(open(f"{E}/efter/assets/world/{t}navigation.json"))["cleared_props"]); pl={p["name"]:p["node"] for p in d["places"]+d["sites"]}; dr={q["building"]:q["node"] for q in d["doors"]}
        near=lambda p:min(range(len(N)),key=lambda n:math.dist(N[n],p))
        for ch in L.chains(d,0):
            if pl["The Lanthorn"] in (ch[0],ch[-1]) : print("  ",k,"Lanthorn-kedja",corners([N[n] for n in ch]),touch([N[n] for n in ch],cl) if k=="fore" else "")
        for name,a,b in (("Fabric Way",near((53.875,132.875)),near((80.625,66.625))),("mot Needle",near((-120.04,164.62)),near((-111.25,155.0)))):
            r,w=route(d,a,b); print("  ",k,name,"%.0f m"%r,corners(w)[:14],touch(w,cl) if k=="fore" else "")
