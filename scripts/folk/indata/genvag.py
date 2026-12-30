"""Vilka sparade vägar är genvägar som inte fanns förut, och går någon genom ett hus?"""
from vag import ROT, HAR, ARB
import sys, json, math
R=ROT+"/".rstrip("/"); sys.path[:0]=[R+"/scripts"]; sys.dont_write_bytecode=True
import nav_links as L
plan=json.load(open(R+"/lore/places/ombreval_buildings.json"))["buildings"]
def inside(p,ring):
    c=False
    for (ax,az),(bx,bz) in zip(ring,ring[1:]+ring[:1]):
        if (az>p[1])!=(bz>p[1]) and p[0]<(bx-ax)*(p[1]-az)/(bz-az)+ax: c=not c
    return c
def houses(w):
    out=set()
    for a,b in zip(w,w[1:]):
        n=max(1,int(math.dist(a,b)/.5))
        for k in range(n+1):
            p=(a[0]+(b[0]-a[0])*k/n,a[1]+(b[1]-a[1])*k/n)
            out|={q["id"] for q in plan if min(x for x,_ in q["polygon"])<=p[0]<=max(x for x,_ in q["polygon"]) and min(z for _,z in q["polygon"])<=p[1]<=max(z for _,z in q["polygon"]) and inside(p,q["polygon"])}
    return sorted(out)
for t in ("","terraces/"):
    a,b=(json.load(open(ARB+"/"+k+"/assets/world/"+t+"navigation.json")) for k in ("fore","efter")); NA=a["nodes"]; la=L.Links(NA,a["edges"]); use=[n for n in la.near]
    print("==",t or "platt")
    for k,ways in (("kept",[w[1:] for w in b["kept_ways"]]),("leaf",b.get("leaf_ways",[]))):
        for w in ways:
            run=sum(math.dist(p,q) for p,q in zip(w,w[1:])); p,q=(min(use,key=lambda n:math.dist(NA[n],e)) for e in (w[0],w[-1])); off=math.dist(NA[p],w[0])+math.dist(NA[q],w[-1]); old=la.between(p,q,1500); h=houses(w)
            if old>run*2+40 or (h and k=="kept"): print("  ",k,"%.0f m"%run,"förut %.0f"%old,"(ändar %.1f m bort)"%off,[round(v,1) for v in w[0]],[round(v,1) for v in w[-1]],"hus",h)
