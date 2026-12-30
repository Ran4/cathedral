"""vyer.py STRACKA : kamerorna till look.py for en stracka, ur (kant,u,d,h -> u,d,h,vinkel)"""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
_os.makedirs(HERE + '/ut', exist_ok=True)
import sys, json, subprocess
import numpy as np
sys.path.insert(0,HERE)
from plan55 import side
MARK={}
def mark(x,z):
    if _os.environ.get('CITY')=='level': return 0.0
    n='norr' if x>225 and z>-200 or x>300 else 'ost'
    if n not in MARK: MARK[n]=np.load(HERE+'/ut/mark-'+n+'.npz')
    g=MARK[n]; i=int(round((x-float(g['x0']))/.5)); j=int(round((z-float(g['z0']))/.5)); h=g['h']; return float(h[min(max(i,0),h.shape[0]-1),min(max(j,0),h.shape[1]-1)])
V=json.load(open(_os.environ.get('VYER') or HERE+'/indata/vyer.json'))
def args(name,only=None):
    e,vs=V[name]; a,w,L,n=side(e); out=[]
    for lab,u,d,h,tu,td,th,fov in vs:
        if only and lab not in only: continue
        p,q=a+w*u+n*(1.6+d),a+w*tu+n*(1.6+td); g=q-p; yaw=np.degrees(np.arctan2(-g[0],-g[1])); up=(mark(*q)+th)-(mark(*p)+h); pitch=np.degrees(np.arctan2(up,np.hypot(*g)))
        out.append('%s=%.2f,%.2f,%.1f,%.1f,%g'%(lab,p[0],p[1],yaw,pitch,fov))
    return ' '.join(out)
if __name__=='__main__': print(args(sys.argv[1],sys.argv[2:] or None))
