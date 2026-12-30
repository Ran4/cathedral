"""Spegel av provet no_sky_comes_through_the_simple_form."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys; sys.path.insert(0,str(PROV))
from packlas import *
S=.25
def hidden(bs,f,mid,skip_back=False):
    al=np.array([-f['out'][1],f['out'][0]]); out=set()
    for b in bs:
        q=b['p'][:,[0,2]].astype(float)+mid-f['middle']; p=np.stack([q@al,b['p'][:,1]],1)/S
        if skip_back and b['name']=='tile':
            d=q@f['out']; flat=np.ptp(d[b['i']],axis=1)<.01; idx=b['i'][~flat]
        else: idx=b['i']
        t=p[idx]; size=(t[:,1]-t[:,0])[:,0]*(t[:,2]-t[:,0])[:,1]-(t[:,1]-t[:,0])[:,1]*(t[:,2]-t[:,0])[:,0]
        for q in t[size>1e-6]:
            lo,hi=np.ceil(q.min(0)).astype(int),np.floor(q.max(0)).astype(int)
            for x in range(lo[0],hi[0]+1):
                for y in range(lo[1],hi[1]+1):
                    if all((q[(k+1)%3]-q[k])[0]*(y-q[k][1])-(q[(k+1)%3]-q[k])[1]*(x-q[k][0])>=0 for k in range(3)): out.add((x,y))
    return out
tot=[0,0,0]; worst=[]
for name,P in all_packs().items():
    if not P['change']: continue
    for f in P['fronts']:
        if f['kind']!='House' or sum(t[6]>0 for t in f['tents'])<2: continue
        eave=max(t[5]-t[6]*max(t[2]-t[0],t[1]-t[2]) for t in f['tents'] if t[6]>0)
        up=lambda s:{c for c in s if c[1]*S>eave+.3}
        n,s,o=up(hidden(f['near'],f,P['middle'])),up(hidden(f['far'],f,P['middle'])),up(hidden(f['far'],f,P['middle'],True))
        tot[0]+=1; worst.append((len(n-s)/max(len(n),1),name,f['house'],len(n),len(n-s),len(n-o)))
worst.sort(reverse=True); print(tot); print(*worst[:8],sep='\n'); print('utan baksidan, minst',min(w[5]/w[3] for w in worst))
