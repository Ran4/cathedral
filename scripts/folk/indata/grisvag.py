"""Petronels väg och varje gris väg hem, som route.rs väljer dem, före och efter. Vilka saker ändrar dem?"""
from vag import ROT, HAR, ARB
exec(open(HAR+"/kedjor.py").read().split('for t in ("","terraces/"):')[0])
HOUSES=["omb_f0082","omb_f0085","omb_i0520","omb_f0363","omb_f0442","omb_f0006","omb_f0443","omb_i0383","omb_i0480"]; GAP,COUNT=1.70,9
def ways(k,t):
    d=json.load(open(f"{E}/{k}/assets/world/{t}navigation.json")); N=d["nodes"]; near=L.Links(N,d["edges"]).near; pl={p["name"]:p["node"] for p in d["places"]+d["sites"]}; dr={q["building"]:q["node"] for q in d["doors"]}
    far,came,h={pl["The River Gate"]:0.},{},[(0.,pl["The River Gate"])]; g=pl["Chain Well"]
    while h:
        c,n=heapq.heappop(h)
        if n==g: break
        if c>far[n]: continue
        for m,r in near[n].items():
            if c+r<far.get(m,1e9): far[m]=c+r; came[m]=n; heapq.heappush(h,(c+r,m))
    w=[g]
    while w[-1] in came: w.append(came[w[-1]])
    w=w[::-1]; hers={n:far[n] for n in w}; last=far[g]-GAP*(COUNT+1); out={"Petronel":[N[n] for n in w]}
    for b in HOUSES:
        f,nx,h={dr[b]:0.},{},[(0.,dr[b])]
        while h:
            c,n=heapq.heappop(h)
            if c>f[n]: continue
            if n in hers:
                if hers[n]>last: continue
                p=[n]
                while p[-1]!=dr[b]: p.append(nx[p[-1]])
                out[b]=[N[m] for m in p]; break
            for m,r in near[n].items():
                if c+r<f.get(m,1e9): f[m]=c+r; nx[m]=n; heapq.heappush(h,(c+r,m))
    return out,set(d.get("cleared_props",()))
for t in ("","terraces/"):
    a,_=ways("fore",t); b,cl=ways("efter",t); print("==",t or "platt")
    for n in a:
        same=corners(a[n])==corners(b[n]); print("  ",n,"%.0f m"%sum(math.dist(p,q) for p,q in zip(a[n],a[n][1:])),"samma" if same else "ANNAN", "" if same else [x[:2] for x in touch(a[n],cl) if not x[2]] or "inget rör den gamla")
