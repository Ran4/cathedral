"""De tretton röda ur 1218, fall för fall, mot fore och efter."""
from vag import ROT, HAR, ARB
import json, math, re, sys, numpy as np
R=ROT+"/".rstrip("/"); E=ARB+""
D={(k,t):json.load(open(f"{E}/{k}/assets/world/{t}navigation.json")) for k in ("fore","efter") for t in ("","terraces/")}
P=lambda d:{p["id"]:p for p in d["resident_places"]["patches"]}
def bit(k,t):
    g=D[k,t]["grid"]; return g,np.unpackbits(np.fromfile(f"{E}/{k}/assets/world/{t}navigation.bin",np.uint8))[:g["w"]*g["h"]].reshape(g["h"],g["w"])
for t in ("","terraces/"):
    a,b=D["fore",t],D["efter",t]; pa,pb=P(a),P(b); sp=lambda d:{tuple(s["xz"]) for p in d["resident_places"]["patches"] for s in p["spots"]}
    print("==",t or "platt","nya platser",len(sp(b)-sp(a)),"nya lappar",len(set(pb)-set(pa)))
    for n in ("rp_named_moorings_3_e3_c1","rp_omb_i0320_e1_c0"):
        for d,pp in (("fore",pa),("efter",pb)):
            q=pp.get(n); print("  ",n,d,None if not q else ([s["xz"] for s in q["spots"]],"nod",[round(v,2) for v in D[d,t]["nodes"][q["graph_node"]]],"väg",[[round(v,2) for v in w] for w in q["graph_path"]],"hem",[[round(v,2) for v in w] for w in q["home_path"]]))
    for d,pp in (("fore",pa),("efter",pb)):
        N=D[d,t]["nodes"]; bad=[(p["id"],s["xz"],q["building"],round(math.dist(s["xz"],N[q["node"]]),2)) for p in D[d,t]["resident_places"]["patches"] for s in p["spots"] for q in D[d,t]["doors"] if abs(N[q["node"]][0]-s["xz"][0])<2 and math.dist(s["xz"],N[q["node"]])<2]; print("   under 2 m från en dörr",d,bad)
    print("   nod 5024, 5026:",[(d,[[round(v,2) for v in D[d,t]["nodes"][n]] for n in (5024,5026,67,70,311)]) for d in ("fore","efter")])
    g,A=bit("fore",t); _,B=bit("efter",t); c=lambda x,z:(int((z-g["z0"])*4),int((x-g["x0"])*4))
    print("   naven (277.75, 103.64)",A[c(277.754,103.641)],B[c(277.754,103.641)])
    for d in ("fore","efter"):
        N=D[d,t]["nodes"]; L=[(x,y) for x,y,*_ in D[d,t]["edges"] if min(math.dist(N[x],(-48.5,-5.)),math.dist(N[y],(-48.5,-5.)))<7]; print("   vid Lanthorn",d,sorted({(tuple(round(v,1) for v in N[x]),tuple(round(v,1) for v in N[y])) for x,y in L}))
props=json.load(open(R+"/assets/world/door_props.json"))["props"]; print("saker nära naven:",[(p["name"],p["ring"],p["name"] in D["efter",""]["cleared_props"],p["name"] in D["efter","terraces/"]["cleared_props"]) for p in props if math.dist(np.mean(p["ring"],0),(277.75,103.64))<4])
