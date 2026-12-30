from vag import ROT, HAR, ARB
import json, math, numpy as np
R=ROT+"/assets/world/"
d=json.load(open(R+"terraces/navigation.json")); g=d["grid"]; M=np.unpackbits(np.frombuffer(open(R+"terraces/navigation.bin","rb").read(),np.uint8))[:g["w"]*g["h"]].reshape(g["h"],g["w"])
gate=[d["nodes"][p["node"]] for p in d["places"] if p["name"]=="The Stone Gate"][0]; print("gate",gate)
def free(p,r=3.):
    c,k=(p[0]-g["x0"])*4,(p[1]-g["z0"])*4; n=int(r*4)+1; best=r
    if not M[int(k),int(c)]: return -1
    for i in range(int(k)-n,int(k)+n+1):
        for j in range(int(c)-n,int(c)+n+1):
            if not M[i,j]:
                dx=max(j-c,0,c-j-1); dz=max(i-k,0,k-i-1); best=min(best,math.hypot(dx,dz)/4)
    return best
def road(b,nxt=(264.25,96.75)):
    P=[tuple(gate)]+b+[nxt]; dots=[]
    for p,q in zip(P,P[1:]):
        n=int(math.dist(p,q)*4); dots+=[(p[0]+(q[0]-p[0])*i/n,p[1]+(q[1]-p[1])*i/n) for i in range(n)]
    out=[]
    for i in range(4,len(dots)-4):
        a,m,f=dots[i-4],dots[i],dots[i+4]; L=math.dist(a,f); s=((f[1]-a[1])/L*1.1,-(f[0]-a[0])/L*1.1)
        if math.dist(m,gate)<8: continue
        out.append((min(free((m[0]+s[0],m[1]+s[1])),free((m[0]-s[0],m[1]-s[1]))),tuple(round(v,1) for v in m)))
    return min(out)
for b in ([(284.75,95.75),(279.75,97.25)],[(284.75,96.0),(279.75,97.25)],[(284.75,96.25),(279.75,97.25)],[(284.75,96.5),(279.75,97.25)],[(285.75,96.25),(279.75,97.25)],[(284.75,96.75),(279.75,97.25)],[(287.,96.5),(279.75,97.25)]): print(b,road(b))
for z in np.arange(92,101,.25): print(z,"".join("#." [int(M[int((z-g["z0"])*4),int((x-g["x0"])*4)])] for x in np.arange(268,300,.25)))
