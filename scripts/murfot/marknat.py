import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
_os.makedirs(HERE + '/ut', exist_ok=True)
import sys
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/terrain']
import make_city_ground as m
g=m.Ground(m.OUT,(726,832),(-368.0,-484.0))
for name,(x0,x1,z0,z1) in dict(ost=(-335,340,-484,-360),norr=(220,365,-484,215)).items():
    xs=np.arange(x0,x1+.1,.5); zs=np.arange(z0,z1+.1,.5)
    h=np.array([g.heights([(x,z) for z in zs]) for x in xs])
    np.savez_compressed(HERE+'/ut/mark-'+name+'.npz',x0=xs[0],z0=zs[0],step=.5,h=h); print(name,h.shape,h.min(),h.max())
