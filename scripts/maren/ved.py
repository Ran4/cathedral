"""Speglar src/city/firewood.rs i Python: laser tabellerna ur Rust-kallan, sa att bilden och raekningen foljer den."""
import re, sys; sys.dont_write_bytecode=True
import numpy as np
SRC=open(str(__import__('pathlib').Path(__file__).resolve().parents[2])+'/src/city/firewood.rs').read()
num=lambda s:[float(x) for x in re.findall(r'-?\d+\.\d+',s)]
def const(name):
    return re.search(r'const '+name+r'\b[^=]*=\s*(.*?);\n',SRC,re.S).group(1)
f1=lambda n: num(const(n))[0]
WIDTH,DEPTH,BEHIND,ROW_M,CURVE,GAP,ROUND=(f1(n) for n in ('WIDTH_M','DEPTH_M','BEHIND_M','ROW_M','CURVE_M','GAP_M','ROUND_M')); ROWS=CELLS=5; SIDES=6; CELL=WIDTH/CELLS; SETTLED=.03
assert 'const ROWS: usize = 5;' in SRC and 'const CELLS: usize = 5;' in SRC and 'const SIDES: usize = 6;' in SRC
BARK,CLEFT,SAWN,OLD=(np.array(num(const(n))) for n in ('BARK','CLEFT','SAWN','OLD')); WITHIN=np.full(3,f1('WITHIN'))
BOARDS=np.array(num(const('BOARDS'))).reshape(-1,2); BARK_M=num(const('BARK_M')); CLEFT_M=f1('CLEFT_M')
v2=lambda x,y: np.array([x,y],float)
def billets(ch):
    left=2+int(ch()*4); out=[]; lines=[]
    for k in range(ROWS+1): off=.03*(ch()-.5); lines.append(k*ROW_M+(0 if k%ROWS==0 else off))
    for row in range(ROWS):
        cells=CELLS if row+1<ROWS else left; bare={1:0,2:left if left<CELLS else 99}.get(ROWS-row,99)
        lo,hi=lines[row],lines[row+1]; end=cells*CELL; near=lambda a: a*CELL+.06*(ch()-.5)
        foot=[near(i) for i in range(cells+1)]; head=[near(i-.5) for i in range(cells+2)]
        foot[0]=0;foot[cells]=end;head[0]=0;head[cells+1]=end
        cut=lambda i,k,y: foot[i]+(head[k]-foot[i])*(y-lo)/(hi-lo)
        def wedge(c,pith,bark,curve,op):
            ac=lambda y:(cut(*c[0],y),cut(*c[1],y)); l,r=ac(pith); p=v2((l+r)/2,pith); l,r=ac(bark); rim=[v2(l+GAP,bark),v2(r-GAP,bark)]
            if curve: rim.insert(1,v2((l+r)/2,bark+curve))
            return p,rim,op
        taken=False
        for i in range(cells+1):
            if not taken:
                c=((i,i),(i,i+1)); op=(i==0,i>=bare,i==cells)
                out.append(wedge(c,lo+.02,hi-GAP,0,op) if i in (0,cells) else wedge(c,lo+2*GAP,hi-CURVE,CURVE-.002,op))
            if i==cells: break
            taken=i+1<min(cells,bare) and ch()<.12
            if taken:
                y=lo+ROUND+GAP; p=v2((cut(i,i+1,y)+cut(i+1,i+2,y))/2,y)
                out.append((p,[p+ROUND*v2(np.cos(k%SIDES/SIDES*2*np.pi),np.sin(k%SIDES/SIDES*2*np.pi)) for k in range(SIDES+1)],(False,False,False)))
            else: out.append(wedge(((i,i+1),(i+1,i+1)),hi-2*GAP,lo+CURVE,.002-CURVE,(i>=bare,False,i>=bare)))
    return out,left
cloven=lambda b: not np.array_equal(b[1][0],b[1][-1])
light=lambda a: .70+.30*min(a[1]/.15,1)
def perp(v): return np.array([-v[1],v[0]])
def dice(base):
    f=np.float32; s=[f(f(base[0])*f(12.9)+f(base[2])*f(78.2))]
    def ch():
        s[0]=f(s[0]+f(37.7)); return float(f(np.sin(s[0])*f(4375.8))%f(1))
    return ch
def stack(base,direction,normal,settled=SETTLED):
    base=np.array(base,float); ch=dice(base); al=np.array([direction[0],0,direction[1]]); ou=np.array([normal[0],0,normal[1]]); up=np.array([0,1.,0])
    way=lambda a: al*a[0]+up*a[1]; corner=base-al*WIDTH/2-up*settled-ou*BEHIND; place=lambda a,d: corner+way(a)+ou*d
    P,N,U,C,I=[],[],[],[],[]
    def faces(cs,tris,brush):
        o=len(P)
        for at,out,uv,s in cs: P.append(at);N.append(out/np.linalg.norm(out));U.append(uv);C.append(brush*s)
        for a,b,c in tris:
            p,q,r_=(cs[k][0] for k in (a,b,c)); away=np.cross(q-p,r_-p)@cs[a][1]<0
            I.append([o+k for k in ((a,c,b) if away else (a,b,c))])
    all_,left=billets(ch)
    for b in all_:
        front=DEPTH-.03*ch(); tone=.72+.42*ch(); old=ch(); frm=ch(); board=BOARDS[int(ch()*4)%4]; pith,rim,op=b
        paint=lambda c: c*tone*(1+(OLD-1)*old)
        def side(places,long,br):
            cs=[(place(at,d),way(w),(x,frm+d/long),s*light(at)) for at,w,x in places for d,s in ((0,.55),(front,1.))]
            faces(cs,[t for s in range(len(places)-1) for t in ((2*s,2*s+1,2*s+3),(2*s,2*s+3,2*s+2))],br)
        if op[1]:
            rnd=frm; last=rim[0]; bark=[]
            for at in rim: rnd+=np.linalg.norm(at-last)/BARK_M[0]; last=at; bark.append((at,(at-pith)/np.linalg.norm(at-pith),rnd))
            side(bark,BARK_M[1],paint(BARK))
        for o,e,beyond in ((op[0],rim[0],rim[-1]),(op[2],rim[-1],rim[0])):
            if o:
                ac=perp(e-pith); ac/=np.linalg.norm(ac); w=ac*-np.sign(ac@(beyond-pith)); side([(pith,w,board[0]),(e,w,board[1])],CLEFT_M,paint(CLEFT))
        sawn=lambda at,x,y,s:(place(at,front),ou,(x,y),s*light(at))
        faces([sawn(pith,board[0],frm+.1,.78)]+[sawn(at,board[1],frm+.2*(k%2),1.) for k,at in enumerate(rim)],[(0,a,a+1) for a in range(1,len(rim))],paint(SAWN))
    whole,top=(l*ROW_M-.045 for l in (ROWS-1,ROWS)); behind,below=DEPTH-.06,whole-.025
    ring=lambda x,lo,hi: ([place((a,b),behind) for a,b in ((.02,lo),(x-.02,lo),(x-.02,hi),(.02,hi))],ou)
    e=[(.02,below),(WIDTH-.02,below)]
    for r,l in (ring(WIDTH,.02,whole),ring(left*CELL,whole,top),([place(e[0],0),place(e[1],0),place(e[1],behind),place(e[0],behind)],up)):
        faces([(at,l,(.33,.5),1.) for at in r],((0,1,2),(0,2,3)),WITHIN)
    return tuple(np.array(x) for x in (P,N,U,C,I))
def outline(b): return [b[0],*b[1]] if cloven(b) else b[1][1:]
def apart(a,b):
    most=-9
    for one,other in ((a,b),(b,a)):
        m=np.mean(one,0)
        for k,p in enumerate(one):
            w=perp(one[(k+1)%len(one)]-p); w=w/np.linalg.norm(w); w=w*np.sign((p-m)@w); most=max(most,min((q-p)@w for q in other))
    return most
if __name__=='__main__':
    rnd=0; bad=0; least=9
    for s in range(40):
        seed=[s*3.1]
        def ch(): seed[0]+=.377; return seed[0]%1
        B,left=billets(ch); A=[outline(b) for b in B]; rnd+=sum(not cloven(b) for b in B)
        for i,a in enumerate(A):
            for j in range(i+1,len(A)):
                g=apart(a,A[j]); least=min(least,g)
                if g<=0: bad+=1; print('I VARANDRA',s,i,j,round(g,4))
            low=[p-np.array([0,.03]) for p in a]
            if not any(p[1]<0 for p in low) and not any(apart(low,A[j])<0 for j in range(len(A)) if j!=i): bad+=1; print('HANGER',s,i,B[i])
            if min(p[0] for p in a)<0 or max(p[0] for p in a)>WIDTH or min(p[1] for p in a)<0 or max(p[1] for p in a)>ROWS*ROW_M: bad+=1; print('UTANFOR',s,i)
    print('fel',bad,'runda',rnd,'minsta avstand',round(least,4))
    n=[];v=[];S=[];W=[]
    al,ou=np.array((.8,0,.6)),np.array((.6,0,-.8))
    for q in range(60):
        b=np.array((q*1.7-40,3,11-q*2.9)); P,N,U,C,I=stack(b,(.8,.6),(.6,-.8)); n.append(len(I)); v.append(len(P))
        X=np.cross(P[I[:,1]]-P[I[:,0]],P[I[:,2]]-P[I[:,0]]); assert (np.linalg.norm(X,axis=1)>1e-5).all() and ((X[:,None]*N[I]).sum(-1)>0).all(),'felvand'
        J=I[:-6]; end=(N[J[:,0]]@ou)>.99; S.append(C[J[end]][...,1].mean()/C[J[~end]][...,1].mean()); W.append(np.linalg.norm(X[:-6][end],axis=1).sum()/2/(WIDTH*ROW_M*4))
        for f,e in zip(J,end):
            for a_,b_ in ((0,1),(1,2),(2,0)):
                w=P[f[b_]]-P[f[a_]]; w/=np.linalg.norm(w); same=abs(U[f[a_]][0]-U[f[b_]][0])<1e-5
                if e: assert same==(a_!=0 and b_!=0)
                elif abs(w@ou)>.999: assert same
        d=P-b; assert np.abs(d@al).max()<=.526 and (d@ou).min()>-.216 and (d@ou).max()<.316 and d[:,1].min()>-.031 and d[:,1].max()<.7
    print('trianglar',min(n),'till',max(n),'medel',round(np.mean(n),1),'horn',min(v),max(v),'andar/sidor',round(min(S),2),'andarnas del av fyra rader',round(min(W),2))
    import alla
    T=[len(stack((p[0],0,p[1]),d,m)[4]) for _,p,d,m in alla.spots(alla.doors())]; print('i staden',len(T),'travar',sum(T),'trianglar, forut',168*len(T),'minst',min(T),'mest',max(T))
