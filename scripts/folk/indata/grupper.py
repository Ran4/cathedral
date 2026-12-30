from vag import ROT, HAR, ARB
import json, math, sys, numpy as np
R=ROT+"/".rstrip("/"); E=ARB+""
exec(open(HAR+"/kedjor.py").read().split("def route")[0].split("sys.path")[0]); props={p["name"]:p["ring"] for p in json.load(open(R+"/assets/world/door_props.json"))["props"]}
def sd(p,a,b):
    dx,dz=b[0]-a[0],b[1]-a[1]; t=max(0,min(1,((p[0]-a[0])*dx+(p[1]-a[1])*dz)/((dx*dx+dz*dz) or 1))); return math.dist(p,(a[0]+t*dx,a[1]+t*dz))
for t in ("","terraces/"):
    a,b=(json.load(open(f"{E}/{k}/assets/world/{t}navigation.json")) for k in ("fore","efter")); ib={p["id"] for p in b["resident_places"]["patches"]}; g=b["grid"]; M=np.unpackbits(np.fromfile(f"{E}/efter/assets/world/{t}navigation.bin",np.uint8))[:g["w"]*g["h"]].reshape(g["h"],g["w"])
    print("==",t or "platt",len([1 for p in a["resident_places"]["patches"] if p["id"].startswith("rg_")]))
    for p in a["resident_places"]["patches"]:
        if p["id"].startswith("rg_") and p["id"] not in ib:
            S=[s["xz"] for s in p["spots"]]
            edge=lambda d,s:min((sd(s,d["nodes"][x],d["nodes"][y])-0.7*max(w-.35,0),round(w,2)) for x,y,w in d["edges"] if abs(d["nodes"][x][0]-s[0])<12 and abs(d["nodes"][x][1]-s[1])<12)
            print("  ",p["id"],p["home_building"],S,"öppen",[int(M[int((s[1]-g["z0"])*4),int((s[0]-g["x0"])*4)]) for s in S],"till gående (krav 0.75) förut",[round(edge(a,s)[0],2) for s in S],"nu",[(round(edge(b,s)[0],2),edge(b,s)[1]) for s in S],"sak",sorted((round(min(math.dist(c,s) for c in r for s in S),1),n,n in b["cleared_props"]) for n,r in props.items() if min(math.dist(c,s) for c in r for s in S)<2.5)[:3])
