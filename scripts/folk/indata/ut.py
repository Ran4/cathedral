"""Hela rollistan: står den som börjar dagen på öppen mark, och når hen en gatunod inom 30 m?  ut.py [FÖRE] jämför"""
from vag import ROT, HAR, ARB
import sys, json, glob; sys.path[:0]=[HAR]; sys.dont_write_bytecode=True
from nat import Nav, dist
R=ROT+"/"; F=ARB+"/fore/assets/world/"
cast={c["id"]:(c["name"],c["spawn_location"]) for c in (json.load(open(f)) for f in glob.glob(R+"lore/characters/*/*.json")) if isinstance(c,dict) and c.get("spawn_location")}
for t in ("","terraces/"):
    n=Nav(t); o=Nav(t,F+t+"navigation.json",F+t+"navigation.bin"); print("==",t or "platt",len(cast),"i rollistan"); shut=lost=0; long=[]
    for i,(name,s) in sorted(cast.items()):
        p=(s["x"],s["z"]); a,b=o.seg(p,p),n.seg(p,p)
        if a and not b: shut+=1; print("   STÄNGD nu:",i,name,p)
        if not b: continue
        w=n.street(p); u=o.street(p) if a else None
        if not w: lost+=1; print("   INGEN VÄG:",i,name,p,"förut",bool(u)); continue
        l=sum(dist(x,y) for x,y in zip(w[1],w[1][1:]))
        if i=="p009u": print("   p009u Grigor Pike: %.1f m ut"%l)
        if u and l>sum(dist(x,y) for x,y in zip(u[1],u[1][1:]))+8: long.append((i,name,round(l,1)))
    print("   stängda",shut,"| utan väg",lost,"| mer än 8 m längre ut",long)
