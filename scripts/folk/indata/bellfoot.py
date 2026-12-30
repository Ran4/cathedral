"""src/city/bellfoot_wait.rs och aisles.rs i Python, funktion for funktion. Ingen kompilering: ett rakneprov."""
from vag import ROT, HAR, ARB
import math
from nat import dist
MIDDLE,RETURN,BEND,OUTER=37.50,33.21,33.375,31.80
BASKETS=[(35.70,-170.0,.34),(35.65,-171.1,.30)]
CRATE=(35.55,-172.65,.7,.5)
RAD=.35
OPEN=[[34.45,-169.1,35.15,-164.9],[39.95,-171.26,40.65,-167.86]]
MZ=-163.4
SQUARE,ARCH,CROSSING,GATE,YARD=(OUTER,-168.125),(34.80,-168.125),(MIDDLE,-168.5),(40.30,-168.875),(41.80,-168.875)
THROUGH=[SQUARE,ARCH,CROSSING,GATE,YARD]
AISLE=[(37.5,-167.125),(37.5,-169.625),(37.5,-171.625),(37.5,-173.625)]
ALT=[(33.93,-166.625),(32.625,-174.90),(33.93,-169.875),(38.25,-166.75),(38.25,-174.20),(38.25,-170.3125),(38.25,-171.625),(38.25,-172.90),(36.78,-170.40),(35.625,-167.125),(35.875,-165.625),(36.825,-164.25)]
dist=math.dist
def clearance(route,feet):
    best=math.inf
    for a,b in zip(route,route[1:]):
        dx,dz=b[0]-a[0],b[1]-a[1]
        for p in feet:
            t=max(0.,min(1.,((p[0]-a[0])*dx+(p[1]-a[1])*dz)/max(dx*dx+dz*dz,1e-10)))
            if t==0. and a==route[0] and dist(b,p)>dist(a,p): continue
            best=min(best,math.hypot(a[0]+dx*t-p[0],a[1]+dz*t-p[1]))
    return best
def goods(a,b,radius):
    if min(a[1],b[1])>-169. or min(a[0],b[0])>37. or max(a[0],b[0])<34. or max(a[1],b[1])<-174.: return True
    dx,dz=b[0]-a[0],b[1]-a[1]; l2=dx*dx+dz*dz
    for (x,z,r) in BASKETS:
        x-=a[0]; z-=a[1]; t=max(0.,min(1.,(x*dx+z*dz)/l2)) if l2>0 else 0.
        lim=(r+radius)**2
        if t==0. and l2>0 and (x-dx)**2+(z-dz)**2>=lim: continue
        if (x-t*dx)**2+(z-t*dz)**2<lim: return False
    t0,t1=0.,1.; ins=True; esc=False; margin=math.inf
    for o,d,c,s in ((a[0],dx,CRATE[0],CRATE[2]),(a[1],dz,CRATE[1],CRATE[3])):
        c-=o; e=s*.5+radius; ins&=abs(c)<=e; gap=e-abs(c)
        if gap<margin: margin=gap; esc=d*c<=0. and abs(d-c)>e
        if abs(d)<1e-10:
            if abs(c)>e: return True
        else:
            en,ex=(c-e)/d,(c+e)/d; t0=max(t0,min(en,ex)); t1=min(t1,max(en,ex))
    return t0>t1 or (ins and esc)
def inside(p,west):
    arch,gate=[x0<=p[0]<=x1 and z0<=p[1]<=z1 for x0,z0,x1,z1 in OPEN]
    room=(31.90<=p[0]<34.45 and p[1]<=-165.25) if west else (35.15<=p[0]<39.95 and p[1]<=MZ)
    return arch or (gate and not west) or (room and p[1]>=-176.5)
def door_on(d,a,b):
    dx,dz=b[0]-a[0],b[1]-a[1]
    num,den={'M':(MZ-a[1],dz),'A':(35.15-a[0],dx),'G':(39.95-a[0],dx)}[d]
    if den==0: return None
    t=num/den; at=(a[0]+dx*t,a[1]+dz*t)
    met=35.15<=at[0]<=39.95 if d=='M' else -176.5<=at[1]<=MZ
    return t if 0<=t<1 and met else None
def first_door(w):
    for a,b in zip(w,w[1:]):
        m=[(door_on(d,a,b),i,d) for i,d in enumerate('MAG') if door_on(d,a,b) is not None]
        if m: return min(m)[2]
def by_opening(f,path): return any(door_on('A',a,b) is not None or door_on('G',a,b) is not None for a,b in zip([f]+path,path))
def utr(f,t):
    return [(RETURN,f)]+([(RETURN,-169.875),(BEND,-170.875),(BEND,t)] if t<=-170.875 else [(RETURN,t)])
def from_opening(nav,f,path,leaving):
    wi=lambda p: inside(p,True) or inside(p,False) or any(x0<=p[0]<=x1 and z0<=p[1]<=z1 for x0,z0,x1,z1 in ((33.40,-165.25,34.45,-165.0),(40.65,-171.6,41.40,-167.6)))
    whole=path[::-1]+[f] if leaving else [f]+path
    place=whole[-1]; west=place[0]<34.45
    e=next((k for k,p in enumerate(whole) if wi(p)),0)-1; k=None
    if e>=0 and first_door(whole[e:]) in ('A','G'): k=e
    if k is None: k=max((k for k,p in enumerate(whole[:-1]) if not wi(p)),default=0)
    at,d=whole[k],first_door(whole[k:])
    if d is None: return None
    st,en=(0,len(path)-1-k) if leaving else (k,len(path))
    porch=inside(at,False) and 35.15<=at[0]<39.95
    same=at[0]<35.15 if west else porch
    def outside(o,b):
        dx,dz=abs(at[0]-o[0]),abs(at[1]-o[1])
        return [o] if dz<=.6*dx or math.hypot(dx,dz)<1.2 else [b,o]
    if d=='M':
        if not west: return None
        way=[(34.375,-162.875),(33.625,-163.875)]+utr(-165.0,place[1])
    elif same: return None
    elif d=='G' and at[0]>=39.95: way=outside(GATE,YARD)
    elif d=='A' and at[0]<34.45 and inside(at,True): way=utr(ARCH[1],at[1])[::-1]+[ARCH]
    elif d=='A' and at[0]<=35.15: way=outside(ARCH,SQUARE)
    else: way=[(MIDDLE,at[1])]
    if d!='M':
        way.append(CROSSING)
        way+= [ARCH]+utr(ARCH[1],place[1]) if west else [(MIDDLE,place[1])]
    def walk(w):
        br=[at]
        for p in w+[place]:
            if dist(br[-1],p)>.01: br.append(p)
        return br
    br=walk(way)
    if not west and not wi(at):
        rd=[(41.125,-162.875),(39.375,-162.875)] if d=='G' else ([(OUTER,-166.8)] if at[1]<-166.8 else [])+[(33.625,-163.875),(34.375,-162.875),(35.125,-162.875),(35.625,-163.125)]
        if d=='G': rd+=[(37.75,-163.125)]+([(MIDDLE,-165.8)] if place[1]<-165.8 else [])
        else: rd+=[(36.125,-164.875),(MIDDLE,-165.125)] if place[1]<=-165.25 else [(MIDDLE,-163.125)]
        rd=walk(rd+[(MIDDLE,place[1])]); ln=lambda w: sum(dist(a,b) for a,b in zip(w,w[1:]))
        if ln(rd)<ln(br): br=rd
    return st,en,br
def at_street(p): return 29.0<=p[0]<=33.15 and -169.50<=p[1]<=-164.80
def loop_end(p): return inside(p,False) and p[1]<=-166.8
def outer_turn(p): return 31.3<=p[0]<32.1 and -166.9<=p[1]<-166.0
def western_join(path,leaving):
    if leaving:
        t=next((i for i,p in enumerate(path) if loop_end(p)),None)
        if t is None: return None
        return next((i for i,p in enumerate(path) if i>t and at_street(p)),None)
    t=max((i for i,p in enumerate(path) if loop_end(p)),default=None)
    if t is None: return None
    return max((i for i,p in enumerate(path[:t]) if at_street(p)),default=None)
def clear(nav,route): return all(nav.seg(a,b) and goods(a,b,RAD) for a,b in zip(route,route[1:]))
def forward_exit(nav,seat,path,turn,feet):
    pick=path[turn]
    if turn+1>=len(path): return False
    nx=path[turn+1]
    if not outer_turn(pick) or not 28.5<=nx[0]<31. or not -170.5<=nx[1]<-167.5 or (pick[0]-seat[0])*(nx[0]-pick[0])+(pick[1]-seat[1])*(nx[1]-pick[1])>=0: return False
    if clearance([seat,nx],feet)<2*RAD or not clear(nav,[seat,nx]): return False
    keep=int(path[0]==seat); del path[keep:turn+1]; return True
def around(nav,br,feet,west):
    width=2*RAD
    if not feet or clearance(br,feet)>=width: return br
    a,b=br[0],br[-1]; S={'best':clearance(br,feet),'br':br}
    def tb(via):
        p=[a]
        for q in list(via)+[b]:
            if dist(p[-1],q)>.01: p.append(q)
        room=clearance(p,feet)
        if room>S['best']+1e-6 and clear(nav,p):
            S['best']=room; S['br']=p; return room>=width
        return False
    if west:
        if a[0]<32. or b[0]<33.: tb([(31.825,a[1]),(31.825,b[1])])
        return S['br']
    if inside(a,False):
        x,z,_=BASKETS[0]
        if z<=a[1]<=z+1.5 and a[0]<x+.75 and b[1]<=z:
            t=[(a[0],z+.79),(max(a[0],x+.425),z+.79),(x+.785,z+.19)]
            if b[0]<MIDDLE and tb(t): return S['br']
            t+=[(MIDDLE,z+.19),(MIDDLE,b[1])]
            if tb(t): return S['br']
        tb([(MIDDLE,a[1]),(MIDDLE,b[1])]); return S['br']
    straight=[(37.75,-163.125),(37.75,-165.10),(MIDDLE,-165.80)]
    ar=[(37.40,-163.125),(38.36,-163.75),(38.30,-165.925),(MIDDLE,-166.025)]
    near=[(36.125,-164.875),(MIDDLE,-165.125)]
    for m in (near,straight,ar):
        for adv in (0.,.5,-.5):
            z=b[1]+adv
            if z>m[-1][1] or z<-176.: continue
            if tb(m+[(MIDDLE,z),(b[0],z)]): return S['br']
    return S['br']
def past_bays(br,feet):
    if not any(abs(q[0]-MIDDLE)<=1.25 and q[1]<-166. for q in feet): return
    for i in range(len(br)-1,0,-1):
        a,b=br[i-1],br[i]
        if a[0]!=MIDDLE or b[0]!=MIDDLE or abs(a[1]-b[1])<=2.5: continue
        t=[p for p in AISLE if min(a[1],b[1])+.35<p[1]<max(a[1],b[1])-.35]
        if a[1]<b[1]: t.reverse()
        br[i:i]=t
def past_return(nav,f,path,feet):
    if not any(inside(q,True) for q in feet): return
    a=f
    for i,b in enumerate(path):
        if 32.<=a[0]<34.45 and -165.25<=a[1]<-162. and 31.<=b[0]<31.9 and -178.<=b[1]<-171.:
            be=[(OUTER,-166.8),(OUTER,-170.625)]; r=[a]+be+[b]
            if clearance([a,b],feet)<.7 and clearance(r,feet)>=.7 and clear(nav,r): path[i:i]=be
            return
        if not 31.<=b[0]<40. or not -177.<=b[1]<-161.: break
        a=b
def mouth(nav,f,path,feet):
    if not any(36.<=q[0]<39.3 and -161.9<=q[1]<-157. for q in feet): return
    raise SystemExit('mouth not ported')
def legacy(f,path):
    if not path: return False
    nx,pl=path[0],path[-1]; west=pl[0]<34.45
    if not inside(pl,west): return False
    if west and outer_turn(nx) and any(loop_end(p) for p in path[:7]): return True
    if not inside(nx,west): return False
    if nx==pl: return pl[1]<=-166. and abs(f[1]-pl[1])>.75 and abs(f[0]-pl[0])>.1 and dist(f,pl)>=1.5
    if west: return 33.45<=nx[0]<33.85
    return 35.30<=nx[0]<36.08 and -167.5<=nx[1]<-164.75
def connector(nav,f,rec,path,wj,leaving,feet):
    place=rec if leaving else path[-1]; west=place[0]<34.45; ins=lambda p: inside(p,west)
    if leaving:
        i=wj if wj is not None else next((i for i,p in enumerate(path) if not ins(p)),len(path)-1); st,en,at=0,i,path[i]
    elif ins(f): st,en,at=0,len(path),rec
    else:
        i=wj if wj is not None else max((i for i,p in enumerate(path) if not ins(p)),default=None)
        st=0 if i is None else i+1; en=len(path); at=path[st-1] if st>0 else rec
    br=[at]
    def add(x,z):
        if dist(br[-1],(x,z))>.01: br.append((x,z))
    short=((ins(at) and dist(at,place)<1.5) or (not west and feet and place[1]>-166. and dist(at,place)<3.2)) and nav.seg(at,place) and goods(at,place,RAD)
    if not short and west:
        if at[0]<31.9 and place[0]<RETURN: add(31.825,place[1])
        else:
            lane=lambda z: BEND if z<=-170.875 else RETURN
            if at[0]<31.9 and at[1]<=-169.875: add(OUTER,-169.60)
            else: add(lane(at[1]),min(at[1],-165.))
            if at[1]>=-169.875 and place[1]<=-170.875: add(RETURN,-169.875); add(BEND,-170.875)
            elif at[0]>=31.9 and at[1]<=-170.875 and place[1]>=-169.875: add(BEND,-170.875); add(RETURN,-169.875)
            add(lane(place[1]),place[1])
    elif not short:
        if ins(at): add(MIDDLE,at[1])
        elif at[0]<36.25 and place[1]<=-165.25: add(36.125,-164.875); add(MIDDLE,-165.125)
        else: add(MIDDLE,-163.125)
        add(MIDDLE,place[1])
    br.append(place)
    return st,en,around(nav,br,feet,west)
def lead(nav,f,path,leg,feet):
    if not path: return True
    nx=path[0]; leaving=leg=='L'; place=f if leaving else path[-1]; west=place[0]<34.45
    if not inside(place,west) or (leg=='R' and not legacy(f,path)): return True
    bx,bz,brr=BASKETS[0]
    rec=(f[0],bz+brr+RAD+.1) if f[1]>=bz and dist(f,(bx,bz))<brr+RAD else f
    op=from_opening(nav,rec,path,leaving)
    wj=western_join(path,leaving) if west else None
    if leaving and op is None and wj is not None and forward_exit(nav,f,path,wj,feet): return True
    st,en,br=op or connector(nav,f,rec,path,wj,leaving,feet); br=list(br)
    if len(br)>1 and not nav.seg(br[0],br[1]):
        r=nav.local(br[0],br[1])
        if r: br=r+br[2:]
    past_bays(br,feet)
    if leaving: br.reverse()
    if rec!=f and st==0: br.insert(0,f)
    if not all(nav.seg(a,b) and goods(a,b,RAD) for a,b in zip(br,br[1:])):
        return 'raw' if by_opening(f,path) else False
    if leaving: br.pop()
    if br and (nx!=f or st!=0): br.pop(0)
    path[st:en]=br
    mouth(nav,f,path,feet)
    if leaving: past_return(nav,f,path,feet)
    return True
def standing(p,margin):
    x,z=p; sl=.45-margin
    if x<35.15: row=(x>=RETURN+.64-sl and x<34.) or (x<=BEND-.70+sl and z<=-171.25+sl)
    elif x<MIDDLE: row=x>=35.5 and x<=MIDDLE-.64+sl and (x<=36.325+sl or z<-170.+sl or z>-165.25-sl)
    else: row=x>=MIDDLE+.70-sl and z<=-166.725+sl and x<=(38.70 if z<=-175.2 else 38.27+sl)
    return row and -176.<=z<=-163.32 and x>=32.15 and goods(p,p,margin) and clearance(THROUGH,[p])>=1.05-sl

def legd(a,b,q):
    dx,dz=b[0]-a[0],b[1]-a[1]; t=max(0.,min(1.,((q[0]-a[0])*dx+(q[1]-a[1])*dz)/max(dx*dx+dz*dz,1e-10))); return math.hypot(a[0]+dx*t-q[0],a[1]+dz*t-q[1])
def near(w,f): return min(legd(a,b,q) for a,b in zip(w,w[1:]) for q in f)
def covered(p):
    """walk_rain_surface i layout.rs, for golvhojd 0,91 och huvudhojd: ar det tak over punkten?"""
    x,z=p; r=lambda x0,x1,z0,z1: x0<=x<=x1 and z0<=z<=z1
    decks=[(32.15,42.05,-168.,-166.),(32.15,41.55,-176.5,-174.72),(41.55,42.05,-176.25,-174.72),(34.45,35.15,-176.5,-163.5),(39.95,40.65,-176.5,-163.5),
           (35.15,38.50,-176.5,-163.5),(38.45,38.72,-176.5,-163.5),(34.45,38.72,-163.70,-163.32),(32.15,34.45,-174.72,-168.),(38.95,42.05,-174.72,-168.)]
    return any(r(*d) for d in decks)
def seats(nav):
    baked=[tuple(s['spot']['xz']) for s in nav.doc['resident_places']['shelter_spots'] if s['shelter']=='bellfoot_passage']
    ok=[p for p in baked if standing(p,.45)]; assert len(baked)==18 and len(ok)==6,(len(baked),len(ok))
    return ok+ALT
