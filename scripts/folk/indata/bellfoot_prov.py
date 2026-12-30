"""Bellfoots prov raknade pa de bakade naten, i bada staderna. Namnen ar provens i Rust.
bash .../16-tomma-gator/fritt.sh /usr/bin/python3 prov.py [en del av ett namn]"""
from vag import ROT, HAR, ARB
import struct, sys, time, traceback
from nat import *; from bellfoot import *
CITIES=[('platta',Nav()),('klattrande',Nav('terraces/'))]
LEVEL=CITIES[0][1]; N=LEVEL.nodes
BEFORE=[(33.93,-168.30),(38.25,-169.00),(36.125,-168.60)]; ENDS=[(25.875,-174.125),(68.875,-159.125)]
without=lambda s,*p:[q for q in s if q not in p]
legs=lambda w: list(zip(w,w[1:]))

def bellfoot_nobody_waits_on_the_way_from_the_arch_to_the_gate():
    S=seats(LEVEL); low=min(near(THROUGH,[p]) for p in S); assert low>=1.05,low
    n=0
    for i in range(90):
        for j in range(140):
            p=(32.03+.1*i,-176.98+.1*j); o=near(THROUGH,[p])
            assert not standing(p,.45) or o>=1.05,(p,o)
            assert not standing(p,.35) or o>=.949,(p,o)
            n+=standing(p,.45)
    assert n>100,n
    for p in BEFORE: assert covered(p) and goods(p,p,.45) and near(THROUGH,[p])<.45 and not standing(p,.35),p
    return 'narmaste plats %.2f m (krav 1,05), %d egna platser provade'%(low,n)

def bellfoot_a_walk_by_the_arch_or_the_gate_is_laid_where_nobody_stands():
    S=seats(LEVEL); sq,ya,bw=(28.,-168.5),(47.,-168.5),(37.5,-158.9); low=9
    for s in S:
        oth=without(S,s); west=s[0]<34.45
        for st,ex in ((sq,not west),(ya,True),(bw,False)):
            if west and st==bw: continue
            c=from_opening(LEVEL,st,[s],False); assert (c is not None)==ex,(st,s)
            if c is None: continue
            assert c[:2]==(0,1) and c[2][0]==st and c[2][-1]==s; low=min(low,near(c[2],oth)); assert low>=.65,c
            assert from_opening(LEVEL,s,[st],True)==(0,0,c[2]),(s,st)
    over=sum(near([ya,s],without(S,s))<.35 for s in S); assert over>3,over
    return 'narmast %.3f m (krav 0,65), motfall %d (krav >3)'%(low,over)

PACE,AV,PM,STAGE=2.1,1.2,.9,32.
def step(nav,who,centre,dt=.05):
    """World::step_movement utan nal, lasta dorrar, vagnar och regnplatser. who: id -> [plats, vag], i id-ordning."""
    ids=sorted(who); at=lambda p,r: dist(p,centre)<=r
    fr=[(i,tuple(who[i][0])) for i in ids if at(who[i][0],STAGE+AV)]
    for i in ids:
        s,path=who[i]; s=tuple(s)
        if not path: continue
        t=path[0]; d=dist(s,t); st=PACE*dt; pop=d<=st
        te=t if pop else (s[0]+(t[0]-s[0])/d*st,s[1]+(t[1]-s[1])/d*st)
        assert nav.seg(s,te),(i,s,te)
        new=te
        if pop: path=path[1:]
        if new!=s and at(new,STAGE):
            px=pz=0.; c=0
            for j,p in fr:
                if j==i: continue
                ax,az=new[0]-p[0],new[1]-p[1]; dd=math.hypot(ax,az)
                if not 1e-6<=dd<AV: continue
                px+=ax/dd*(1-dd/AV); pz+=az/dd*(1-dd/AV); c+=1
                if c==6: break
            pl=math.hypot(px,pz)
            if pl>1e-6:
                dx,dz=new[0]-s[0],new[1]-s[1]; dl=math.hypot(dx,dz); dx/=dl; dz/=dl
                if px*dx+pz*dz<-.7*pl: px+=-dz*pl; pz+=dx*pl
                l=math.hypot(px,pz); m=min(l,PM*dt)/l; ca=(new[0]+px*m,new[1]+pz*m)
                if nav.seg(s,ca) and nav.seg(new,ca) and (not path or nav.seg(ca,path[0])): new=ca
        who[i]=[new,path]

def bellfoot_whoever_passes_comes_through_while_eighteen_wait():
    out=[]
    for city,nav in CITIES:
        S=seats(nav); sq,ya=ENDS; there=[nav.nodes[n] for n in nav.between(sq,ya)]
        for q in (THROUGH[1],THROUGH[3]): assert any(dist(p,q)<.5 for p in there),(city,q,there)
        assert near(there,BEFORE)<.45
        who={'waits%d'%k:[p,[]] for k,p in enumerate(S)}; goal={}; lanes=9
        for k,(a,b) in enumerate(((sq,ya),(ya,sq))):
            r=nav.between(a,b)
            for lane in (-1.,1.):
                w=nav.offset(r,lane); lanes=min(lanes,near(w,S)); assert near(w,S)>=.60,(city,lane,near(w,S))
                i='passes%d%d'%(k,lane); who[i]=[w[0],w[1:]]; goal[i]=w[-1]
        low=9; last=0
        for k in range(800):
            step(nav,who,THROUGH[2])
            for i in goal:
                m=min(dist(who[i][0],q) for q in S); low=min(low,m); assert m>=.60,(city,i,who[i][0],m)
                if who[i][1]: last=k+1
        for i,g in goal.items(): assert not who[i][1] and dist(who[i][0],g)<.1,(city,i,who[i])
        out.append('%s: banan %.2f m och gangarna %.2f m fran narmaste vantande (krav 0,60), alla framme efter %.1f s av 40'%(city,lanes,low,last*.05))
    return '; '.join(out)

def bellfoot_whoever_waits_comes_and_goes_by_all_three_doors():
    out=[]
    for city,nav in CITIES:
        S=seats(nav); by=0; strt=9; low=[9,None]; far=0
        def check(leg,w,oth):
            f=w[0]; p=list(w[1:]); r=lead(nav,f,p,leg,oth); assert r in (True,'raw'),(city,leg,f,w[-1],r)
            assert p[-1]==w[-1]; p=[f]+p
            assert all(nav.seg(a,b) and goods(a,b,RAD) for a,b in legs(p)),(city,leg,p)
            m=near(p,oth); assert m>=.65,(city,leg,r,m,p)
            if m<low[0]: low[:]=[m,(f,w[-1])]
            return p
        under=lambda p: inside(p,True) or inside(p,False); changes=lambda w: sum(under(a)!=under(b) for a,b in legs(w)); rnd=0
        for st in ((27.,-169.),(31.4,-177.9),(47.,-168.),(43.,-175.),(41.2,-163.6),(37.5,-158.9),(31.,-157.)):
            for s in S:
                oth=without(S,s); w=nav.local(st,s); assert w,(city,st,s)
                if by_opening(st,w): by+=1; strt=min(strt,near(w,oth))
                check('A',w,oth); check('L',w[::-1],oth)
        assert by>40,by; assert strt<.2,strt
        for f in ((3.625,-178.625),ENDS[1]):
            for s in S:
                oth=without(S,s)
                for lane in (-1.,1.):
                    c=nav.connected(f,s,lane); g=nav.connected(s,f,lane); assert c and g,(city,f,s,lane)
                    for leg,w in (('A',c),('L',g)): rnd+=changes(w)>1; p=check(leg,w,oth); assert changes(p)==1,(city,leg,changes(p),p); far+=1
        assert rnd>4,rnd
        for a in S:
            for b in S:
                if a!=b: w=nav.local(a,b); assert w; check('A',w,without(S,a,b))
        out.append('%s: %d av 126 genom valvet eller grinden (krav >40), %d langvaga varav %d med slinga fore regeln och 0 efter, narmast %.3f m (krav 0,65)'%(city,by,far,rnd,low[0]))
    return '; '.join(out)

def bellfoot_detours_cover_both_directions_and_keep_the_public_route():
    nav=LEVEL; gate,pivot=N[563],N[562]; along=seats(nav); low=9
    for vis in ((37.50,-165.20),(37.50,-172.0)):
        s=(38.25,-171.625); along=without(along,s); nb=along+[vis]
        path=[pivot,s]; assert lead(nav,gate,path,'A',nb) is True
        out=[pivot,gate]; assert lead(nav,s,out,'L',nb) is True
        path=[gate]+path; assert out==path[::-1][1:]
        for a,b in legs(path): assert nav.seg(a,b)
        low=min(low,near(path,nb)); assert low>=.70,low
    join,street=N[4690],N[4689]
    for s in [p for p in along if p[0]<34.45]:
        out=[N[566],gate,pivot,gate,N[566],join,street]; oth=without(along,s); assert lead(nav,s,out,'L',oth) is True
        if -174.<=s[1]<-167.: assert out==[street],(s,out)
        else: assert out[-2:]==[join,street],(s,out)
        assert all(p[0]<34.45 for p in out); w=[s]+out; assert all(nav.seg(a,b) for a,b in legs(w)); low=min(low,near(w,oth)); assert low>=.70,(s,low)
    return 'narmast %.3f m (krav 0,70)'%low

def pack_solids():
    b=open(R+'/assets/places/bellstand.bin','rb').read(); assert b[:8]==b'BELLSTD1',b[:40]; p=8
    word=lambda: struct.unpack_from('<I',b,p)[0]
    nb=word(); p+=4; ns=word(); p+=4
    for _ in range(nb):
        c,i=struct.unpack_from('<II',b,p+8); p+=16+c*32+i*4
    out=[]
    for _ in range(ns):
        c=word(); p+=4; lo,hi=struct.unpack_from('<ff',b,p); p+=8
        v=struct.unpack_from('<%df'%(2*c),b,p); p+=8*c; out.append(([(34.+v[2*k],-183.+v[2*k+1]) for k in range(c)],lo,hi))
    assert p==len(b); return out
def in_poly(q,r): return sum((a[1]>q[1])!=(b[1]>q[1]) and q[0]<(b[0]-a[0])*(q[1]-a[1])/(b[1]-a[1])+a[0] for a,b in zip(r,r[1:]+r[:1]))%2==1
def away(r,q): return 0. if in_poly(q,r) else min(legd(a,b,q) for a,b in zip(r,r[1:]+r[:1]))
def beside(r,w):
    n=max(1,math.ceil(dist(*w)/.05)); (a,b)=w; return min(away(r,(a[0]+(b[0]-a[0])*k/n,a[1]+(b[1]-a[1])*k/n)) for k in range(n+1))
def a_loaded_cart_goes_under_the_arch():
    ROAD=[(32.44,-198.41),(33.38,-201.88),(34.94,-205.49),(39.75,-216.10)]; PORCH=(34.45,-176.5,40.65,-163.5); BOARDS=(10.3,-171.,23.3,-163.); out=[]
    on=lambda r,b,e: all(b[0]-e<=x<=b[2]+e and b[1]-e<=z<=b[3]+e for x,z in r)
    every=pack_solids()
    for city,nav in CITIES:
        nr=[n for n,p in enumerate(nav.nodes) if dist(p,(20.,-190.))<60]
        ways=[((nav.nodes[n],nav.nodes[t]),w) for n in nr for t,w,_ in nav.adj[n] if t>n]
        for q in ROAD: d=min(dist(p,q) for p in nav.nodes); assert d<.3,(city,q,d)
        slack=[9.,None]
        def hit(s,note=False):
            r,lo,hi=s; bur=1.9 if on(r,PORCH,.002) else 2.5
            if hi<=1.9: return False
            cx=sum(p[0] for p in r)/len(r); cz=sum(p[1] for p in r)/len(r); rad=max(dist(p,(cx,cz)) for p in r)
            if lo<bur:
                for w,wide in ways:
                    if legd(w[0],w[1],(cx,cz))-rad>wide+.3: continue
                    d=beside(r,w)-wide
                    if note and d<slack[0]: slack[:]=[d,(w,wide,lo,r)]
                    if d<0:
                        if note: print('   TRAFF',city,round(d,3),w,wide,round(lo,2),round(hi,2),[(round(x,2),round(z,2)) for x,z in r])
                        return True
            return lo<3. and any(beside(r,w)<.75 for w in legs(ROAD))
        A,B=(34.9,-201.5),(27.57,-212.06); L=dist(A,B); al=((B[0]-A[0])/L,(B[1]-A[1])/L); mid=((A[0]+B[0])/2,(A[1]+B[1])/2)
        def roof(p): fx,fz=p[0]-mid[0],p[1]-mid[1]; return abs(fx*al[0]+fz*al[1])<=L/2 and abs(fx*al[1]-fz*al[0])<=1.45+.42
        assert any(roof((a[0]+(b[0]-a[0])*k/8,a[1]+(b[1]-a[1])*k/8)) for (a,b),_ in ways for k in range(9)),city
        al2=[s for s in every if not on(s[0],BOARDS,.01) and s[1]>.5]
        hits=[s for s in al2 if hit(s,True)]; assert not hits,(city,len(hits))
        assert any(hit((r,lo-1.8,hi)) for r,lo,hi in al2),city
        out.append('%s: %d vagar, %d delar over 0,5 m, minsta marginal %.2f m (%s)'%(city,len(ways),len(al2),slack[0],slack[1] and (slack[1][0],round(slack[1][2],2))))
    return '; '.join(out)

# De ovriga proven som galler Bellfoot och fragar natet.
def cg(a,b):
    ok=goods(a,b,RAD) and all(legd(a,b,(x,z))>=.80+r for x,z,r in BASKETS) and all(legd(a,b,(x,z))>=.80 for x in (35.2,35.9) for z in (-172.9,-172.4))
    return ok and all(dist(p,(min(max(p[0],35.2),35.9),min(max(p[1],-172.9),-172.4)))>=.80 for p in (a,b))
def bellfoot_rows_clear_both_turns_the_shaft_and_the_goods_at_full_capacity():
    S=seats(LEVEL)
    L=[[(37.50,-161.85),(37.50,-176.148)],[(38.2,-159.0),(36.99,-168.853)],[(38.46,-161.85),(38.46,-164.914),(39.598,-166.373),(39.598,-176.148)],[(39.598,-176.148),(39.598,-167.020),(38.091,-165.514),(38.091,-161.78)],[(33.21,-164.),(33.21,-169.875),(33.375,-170.875),(33.375,-175.625)]]
    for i,p in enumerate(S):
        assert LEVEL.m[LEVEL.g.cell(*p)] and cg(p,p) and standing(p,.45) and covered(p),p
        assert 28.3<=p[0]<=43.8 and -176<=p[1]<=-158
        assert all(dist(p,q)>=1.2 for q in S[:i]),p
        for k in range(19):
            v=-.45+.05*k
            for u in (-.45,.45): assert covered((p[0]+u,p[1]+v)) and covered((p[0]+v,p[1]+u)),(p,u,v)
        assert all(near(l,[p])>=.65 for l in L),p
    for p in [(32.159547,-169.39365),(38.64855,-171.62102),(37.52116,-166.31696),(38.97936,-164.11701),(36.625,-169.625),(36.995,-168.896),(38.25,-166.),(33.443,-168.30),(36.473712,-170.137859)]: assert not standing(p,.45),p
    a=(38.32,-171.625); assert standing((36.437765,-170.164931),.35) and not standing(a,.45) and standing(a,.35) and not standing((38.39,-171.625),.35) and standing((36.847,-164.249),.45)
    return 'minsta avstand mellan tva platser %.2f m'%min(dist(p,q) for i,p in enumerate(S) for q in S[:i])
def bellfoot_final_legs_pass_the_other_seventeen_in_both_directions():
    nav=LEVEL; S=seats(nav); low=9
    for p in S:
        outer=p[0]<35.; entry=N[566 if outer else 563]; via=(33.625,-166.4375) if outer else N[562]
        path=[via,p]; assert lead(nav,entry,path,'A',[]) is True and path[-1]==p
        old=[via,p]; assert lead(nav,entry,old,'R',[]) is True and old==path,(p,old,path)
        loc=[entry,via,p]; assert lead(nav,entry,loc,'A',[]) is True and loc[1:]==path
        back=[via,entry]; assert lead(nav,p,back,'L',[]) is True and back==loc[::-1][1:]
        for j,(a,b) in enumerate(legs(loc)):
            assert nav.seg(a,b) and cg(a,b) and cg(b,a),(p,a,b); low=min(low,near([a,b],without(S,p))); assert low>=.70,(p,a,b)
            rem=path[j:]; assert lead(nav,a,rem,'R',[]) is True and rem==path[j:]
    return 'narmast %.3f m (krav 0,70)'%low
def bellfoot_resten_av_rows():
    nav=LEVEL; S=seats(nav); vis=(36.795,-168.941); nei=(36.246,-168.31); bays=[(38.25,-170.3125),(38.25,-171.625),(36.625,-171.625),(38.25,-173.625)]
    for a,b in [((36.172,-169.030),(38.25,-171.625)),((35.552,-168.653),(36.625,-175.625)),((36.106,-167.256),(38.25,-173.625))]:
        occ=[nei,vis]+without(bays,b); path=[b]; assert lead(nav,a,path,'A',occ) is True and path[-1]==b; s=a
        for q in path:
            assert nav.seg(s,q) and legd(s,q,(35.7,-170))>.74
            for o in occ: assert legd(s,q,o)+1e-6>=min(dist(a,o),.7),(s,q,o)
            if s[0]==MIDDLE and q[0]==MIDDLE: assert dist(s,q)<3
            s=q
    for f in [(36.04,-169.72),(36.10,-169.55),(35.90,-169.45)]:
        assert not goods(f,f,RAD)
        for leg,t in (('L',N[563]),('A',(38.25,-169.))):
            path=[N[562],t]; assert lead(nav,f,path,leg,[]) is True and path[-1]==t and path[0][0]==f[0] and path[0][1]>f[1]
            assert all(nav.seg(a,b) and goods(a,b,RAD) for a,b in legs([f]+path))
    st=(34.375,-162.875); street=(35.125,-162.875)
    for s in ((38.25,-171.625),(38.25,-173.625)):
        path=[street,N[563],(35.75,-165.125),N[562],s]; assert lead(nav,st,path,'A',[]) is True and path[:2]==[street,N[563]]
        nb=[q for q in [(35.549,-166.975),(36.246,-168.31),(36.847,-164.249),(36.26,-165.746),(38.25,-166.75),(38.25,-169.),(38.25,-170.3125),(38.25,-171.625)] if q!=s]; assert near(path,nb)>=.74
    seat=(33.93,-166.625); bend=(31.375,-176.625); err=(31.625,-178.625); oth=without(S,seat); assert not nav.seg(bend,err)
    tail=nav.local(bend,err,15.,4096)
    for feet in ([],oth):
        path=list(tail); assert lead(nav,seat,path,'L',feet) is True and path[-len(tail):]==tail; s=seat; L=0
        for b in path: assert b[1]<=s[1] and nav.seg(s,b) and (not feet or near([s,b],feet)>=.7); L+=dist(s,b); s=b
        assert L<dist(seat,err)+1.25,L
    a=(33.875,-163.625); q=(32.625,-171.625); assert legd(a,bend,q)<.35; path=list(tail); past_return(nav,a,path,[]); assert path==tail
    past_return(nav,a,path,[q]); assert len(path)>len(tail) and path[-len(tail):]==tail and near([a]+path,[q])>=.85
    seat=(33.945,-166.886); path=[N[4690],N[566],N[565],N[563],N[562],N[563],N[565],N[566],seat]; at=N[4689]
    assert legacy(at,path) and lead(nav,at,path,'R',[]) is True and path[0]==N[4690] and path[-1]==seat and not legacy(at,path) and all(p[0]<34.45 for p in path) and all(nav.seg(a,b) for a,b in legs([at]+path))
    far=(32.625,-171.625); blk=((far[0]+at[0])/2,(far[1]+at[1])/2)
    for path,feet in (([N[4690]],[]),([N[4690],at],[blk]),([N[4690],N[566]],[])): old=list(path); assert not forward_exit(nav,far,path,0,feet) and path==old
    seat=(38.625,-175.625); path=[(35.75,-165.125),N[562],seat]; oth=[(36.05,-167.0),(38.25,-173.625),(37.50,-165.20),(38.25,-166.75)]; s=N[563]
    assert legacy(s,path) and lead(nav,s,path,'R',oth) is True and path[-1]==seat
    for n,b in enumerate(path): assert not legacy(s,path[n:]) and nav.seg(s,b) and near([s,b],oth)>=.70,(s,b); s=b
    return 'sex prov i rows.rs'
def bellfoot_waiters_and_goods_in_bellfoot_wait_rs():
    nav=LEVEL; sp=[tuple(s['spot']['xz']) for s in nav.doc['resident_places']['shelter_spots'] if s['shelter']=='bellfoot_passage']
    cov=[i for i,p in enumerate(sp) if covered(p)]; assert cov==[0,1,4,5,6,9,10,11,13,14,15],cov
    pts=[sp[i] for i in cov]+[(32.625,-167.625),(36.625,-167.875),(38.625,-167.875),(36.625,-165.875),(38.625,-165.875),(36.625,-164.125),(38.625,-164.125)]
    for i,p in enumerate(pts):
        assert nav.m[nav.g.cell(*p)] and all(dist(p,q)>=1.74 for q in pts[:i]); e,l=(566,33.625) if p[0]<35 else (563,37.625); a=nav.nodes[e]
        w=[a,(l,a[1]),(l,p[1]),p]
        for u,v in legs(w): assert nav.seg(u,v) and nav.seg(v,u) and goods(u,v,RAD) and goods(v,u,RAD) and near([u,v],without(pts,p))>=.99 if dist(u,v)>0 else 1,(p,u,v)
    box=lambda p: dist(p,(min(max(p[0],35.2),35.9),min(max(p[1],-172.9),-172.4)))
    allp=[tuple(s['spot']['xz']) for s in nav.doc['resident_places']['shelter_spots']]+[tuple(s['xz']) for q in nav.doc['resident_places']['patches'] for s in q['spots']]
    assert min(map(box,allp))>1.0; c=N[562]; old=(35.6608954,-169.3288171); assert not goods(old,old,RAD) and goods(old,c,RAD) and not goods(c,old,RAD)
    far,turn=(36.625,-175.625),(37.625,-169.625); assert not goods(c,far,RAD) and all(goods(u,v,RAD) and nav.seg(u,v) for u,v in ((c,turn),(turn,far),(far,turn),(turn,c)))
    return 'tre prov'
def gile_sleeps_beside_the_way_through_bellfoot_passage():
    bed=(39.2,-165.4); off=lambda p: min(dist(p,(min(max(p[0],x0),x1),min(max(p[1],z0),z1))) for x0,z0,x1,z1 in OPEN)
    for city,nav in CITIES:
        node=nav.nodes[next(p['node'] for p in nav.doc['places'] if p['name']=='Bellfoot Passage')]; assert node==(35.875,-167.125)
        for f in ((26.375,-177.375),node): w=nav.connected(f,bed,.7); assert w and w[-1]==bed and all(nav.seg(a,b) for a,b in legs(w))
        assert off(bed)>2 and off(node)<.8 and all(dist(tuple(s['spot']['xz']),bed)>.7 for s in nav.doc['resident_places']['shelter_spots'])
    return 'utom sjalva gangen till sangen, %.2f m fran noden'%dist(node,bed)
def nobody_walks_into_what_stands_in_the_porch():
    x0,z0,x1,z1=34.45,-176.5,40.65,-163.5; body=[r for r,lo,hi in pack_solids() if lo<4 and hi>=.01 and lo<=1.81 and all(x0-.002<=x<=x1+.002 and z0-.002<=z<=z1+.002 for x,z in r)]
    body+=[[(35.2,-172.9),(35.9,-172.9),(35.9,-172.4),(35.2,-172.4)]]+[[(x+math.cos(k*math.pi/4)*r,z+math.sin(k*math.pi/4)*r) for k in range(8)] for x,z,r in BASKETS]
    for city,nav in CITIES:
        for i in range(int((x1-x0)/.05)):
            for j in range(int((z1-z0)/.05)):
                p=(x0+(i+.47)*.05,z0+(j+.47)*.05)
                if nav.m[nav.g.cell(*p)]: assert not any(in_poly(p,r) for r in body),(city,p)
    return '%d hinder'%len(body)
bad=0
for name,f in [(n,f) for n,f in list(globals().items()) if callable(f) and f.__module__=='__main__' and f.__code__.co_argcount==0 and n not in ('pack_solids',)]:
    if len(sys.argv)>1 and sys.argv[1] not in name: continue
    t=time.time()
    try: r=f(); print('GRONT',name,'-',r,'(%.0f s)'%(time.time()-t),flush=True)
    except Exception as e:
        bad+=1; print('ROTT ',name,'-',repr(e)[:900],flush=True)
        if not isinstance(e,AssertionError): traceback.print_exc()
print('roda:',bad)
