from rot import HERE, IN, ROOT, TEX, UT
import sys, numpy as np
sys.dont_write_bytecode=True; sys.path[:0]=[ROOT+'/scripts/terrain']
import make_city_ground as m
g=m.Ground(m.OUT,(726,832),(-368.0,-484.0))
for name,(x0,x1,z0,z1) in dict(syd=(-366,-250,-480,345),vast=(-345,357,270,344),nord=(250,357,120,344)).items():
    xs=np.arange(x0,x1+.1,.5); zs=np.arange(z0,z1+.1,.5); h=np.array([g.heights([(x,z) for z in zs]) for x in xs])
    np.savez_compressed(UT+'/mark-'+name+'.npz',x0=xs[0],z0=zs[0],step=.5,h=h); print(name,h.shape,round(float(h.min()),2),round(float(h.max()),2))
