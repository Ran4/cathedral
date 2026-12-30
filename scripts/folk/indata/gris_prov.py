"""every_pig_finds_home_in_the_terraced_city, avskrivet ur route.rs och tests.rs.  gris_prov.py [EFTER-ROT] [--ut NAMN …]"""
from vag import ROT, HAR, ARB
import sys, math, heapq
from collections import deque
sys.path[:0]=[HAR]; sys.dont_write_bytecode=True
from nat import Nav, dist
HOUSES=["omb_f0082","omb_f0085","omb_i0520","omb_f0363","omb_f0442","omb_f0006","omb_f0443","omb_i0383","omb_i0480"]; COUNT,GAP,TROT=9,1.70,2.85
DT=float(sys.argv[2]) if len(sys.argv)>2 else 0.05
R=(sys.argv[1] if len(sys.argv)>1 else ROT+"/assets/world").rstrip("/")
nav=Nav(json_path=R+"/terraces/navigation.json",bin_path=R+"/terraces/navigation.bin"); N=nav.nodes
place={p["name"]:p["node"] for p in nav.doc["places"]+nav.doc["sites"]}; door={d["building"]:d["node"] for d in nav.doc["doors"]}
gate,well=N[place["The River Gate"]],N[place["Chain Well"]]
def turnings():
    nodes=nav.between(gate,well); hers={}; walked=0.
    for i,n in enumerate(nodes):
        if i: walked+=dist(N[nodes[i-1]],N[n])
        hers[n]=walked
    last=walked-GAP*(COUNT+1); file=[]
    for h,b in enumerate(HOUSES):
        far={door[b]:0.}; nx={}; heap=[(0.,door[b])]; way=None
        while heap:
            c,n=heapq.heappop(heap)
            if c>far[n]: continue
            if n in hers:
                if hers[n]>last: continue
                way=[n]
                while way[-1]!=door[b]: way.append(nx[way[-1]])
                break
            for to,_,d in nav.adj[n]:
                if c+d<far.get(to,math.inf): far[to]=c+d; nx[to]=n; heapq.heappush(heap,(c+d,to))
        file.append((hers[way[0]],h,N[way[0]],[N[n] for n in way[1:]]))
    return sorted(file,key=lambda f:f[0])
T=turnings(); home=lambda i: HOUSES[T[i][1]]
print("ordning",[(home(i),round(T[i][0]),round(sum(dist(a,b) for a,b in zip([T[i][2]]+T[i][3],T[i][3])))) for i in range(COUNT)])
sub=lambda a,b:(a[0]-b[0],a[1]-b[1])
def lerp(a,b,t): return (a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t)
trail=[(0.,gate)]
def record(p):
    d,last=trail[-1]; step=dist(p,last)
    if step==0: return
    assert step<=2
    if nav.seg(last,p):
        if len(trail)>1:
            s,q=trail[-2]
            if d-s<.05 and d-s+step-dist(q,p)<.001 and nav.seg(q,p): trail.pop()
        trail.append((d+step,p))
    else:
        if not nav.seg(p,p): return
        r=nav.local(last,p,2.,256); assert r; s=d
        for a,b in zip(r,r[1:]): s+=dist(a,b); trail.append((s,b))
    old=trail[-1][0]-GAP*COUNT-1.
    while len(trail)>2 and trail[1][0]<old: trail.pop(0)
def at(s):
    i=next((k for k,(t,_) in enumerate(trail) if not t<s),len(trail))
    if i==0: return trail[0][1]
    t0,a=trail[i-1]
    if i==len(trail): return a
    t1,b=trail[i]; return lerp(a,b,(s-t0)/(t1-t0))
def turn(i,frm,p):
    mouth,way=T[i][2],T[i][3]
    if p==frm or dist(p,mouth)<dist(frm,mouth) or dist(p,mouth)>(8. if way else 30.): return None
    leg=nav.local(p,mouth); assert leg
    path=deque(leg[1:]+way)
    while len(path)>1 and nav.seg(p,path[1]): path.popleft()
    return path
pig=[{"at":gate,"way":"gate"} for _ in range(COUNT)]; nxt=0
way=nav.connected(gate,well,.3); me=gate; todo=deque(way[1:]); waited=0.; near=[]; faults=[]
while waited<120:
    if todo:
        c=todo[0]; l=dist(c,me); st=min(2.1*DT,l); me=lerp(me,c,st/l) if l else c
        if dist(me,c)<1e-6: me=c; todo.popleft()
    else: waited+=DT
    if nxt<COUNT: record(me)
    trav=trail[-1][0]
    for i,g in enumerate(pig):
        old=g["at"]
        if g["way"] in ("gate","file"):
            s=trav-GAP*(COUNT-i)
            if s<0: continue
            g["way"]="file"; to=at(s)
            if nav.seg(old,to): g["at"]=to
            else: g["at"]=next(p for t,p in reversed(trail) if s-2<=t<s and nav.seg(old,p))
            if i==nxt:
                path=turn(i,old,g["at"])
                if path is not None: g["way"]="trot"; g["path"]=path; nxt+=1
        elif g["way"]=="trot":
            to=g["path"][0]; l=dist(to,old); step=TROT*DT
            if l<=step:
                g["at"]=to; g["path"].popleft()
                if not g["path"]: g["way"]="home"
            else: g["at"]=lerp(old,to,step/l)
    for i,g in enumerate(pig):
        if g["way"]!="trot": continue
        if dist(g["at"],me)<=.9: faults.append((home(i),"möter Petronel",me))
        for j,o in enumerate(pig):
            if j==i or o["way"] in ("gate","home"): continue
            d=dist(g["at"],o["at"]); near.append((d,home(i),home(j)))
            if d<=.8: faults.append((home(i),"möter "+home(j),tuple(round(v,1) for v in me),round(d,2),tuple(round(v,1) for v in g["at"]),o["way"]))
print("hemma",sum(g["way"]=="home" for g in pig),"av",COUNT,"| närmast",[ (round(a,2),b,c) for a,b,c in sorted(near)[:1]],"| fel",len(faults),faults[:3])
