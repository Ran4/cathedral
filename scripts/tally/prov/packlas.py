"""Laser stadens frontfiler (FRONTS04) till numpy."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import numpy as np
from pathlib import Path
ROOT=TALLY.parents[1]
class Rest:
    def __init__(s,b): s.b=b; s.a=0
    def take(s,n): r=s.b[s.a:s.a+n]; s.a+=n; return r
    def word(s): return int.from_bytes(s.take(4),'little')
    def fl(s,n,k): return np.frombuffer(s.take(n*k*4),'<f4').reshape(n,k)
    def name(s,n): return s.take(n).rstrip(b'\0').decode()
    def batch(s):
        name=s.name(8); c,i=s.word(),s.word()
        p=s.fl(c,3); n=np.frombuffer(s.take(c*4),'i1').reshape(c,4)[:,:3]/127; s.take(c*4); uv=s.fl(c,2)
        col=np.frombuffer(s.take(c*4),'u1').reshape(c,4)/255*4; idx=np.frombuffer(s.take(i*4),'<u4').reshape(-1,3)
        return dict(name=name,p=p,n=n,uv=uv,c=col,i=idx)
KIND=['House','Ground','Crossing','Way','Stand']
def read(path):
    r=Rest(Path(path).read_bytes()); assert r.take(8)==b'FRONTS04',path
    x,z,width,carts,change=r.fl(1,5)[0]; n=r.word(); fr=[]
    for _ in range(n):
        f=dict(house=r.name(16),other=r.name(16)); f['edge'],f['stretch'],f['cities'],k=[r.word() for _ in range(4)]; f['kind']=KIND[k]
        b,s=r.word(),r.word(); a=[r.word() for _ in range(4)]; m=r.fl(1,4)[0]; f['middle']=m[:2]; f['out']=m[2:]
        for key,c,w in zip(('covered','panes','tents','storeys'),a,(4,6,7,5)): f[key]=r.fl(c,w)
        f['near']=[r.batch() for _ in range(b)]; f['far']=[r.batch() for _ in range(s)]; fr.append(f)
    assert r.a==len(r.b)
    return dict(middle=np.array([x,z]),width=width,carts=carts,change=change,fronts=fr)
def lifts():
    return {l.split('\t')[0]:float(l.split('\t')[1]) for l in (ROOT/'src/city/foundations/houses.tsv').read_text().splitlines()[1:]}
def all_packs():
    out={}
    for f in sorted((ROOT/'assets/places').glob('*.bin')):
        if f.read_bytes()[:8]==b'FRONTS04': out[f.stem]=read(f)
    return out
