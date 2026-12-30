"""Avstand till strackans mitt (hogst 45 m), matrutan, husets avstand och trianglar: ratt.py [STRACKA...]"""
from rot import HERE, IN, ROOT, TEX, UT
import sys, collections
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets, wallfoot as w
names=sys.argv[1:] or [s.name for s in streets.SOUTH_WALL]; fel=0
for name in names:
    st=streets.STREETS[name]; M=np.array(st.middle,float); x0,x1,z0,z1=st.site
    for h,c,meshes,*_,more in fronts.build(st):
        if not c&2 or not meshes: continue
        P=np.concatenate([a['p'] for a in meshes.values() if len(a['p'])]).astype(float); far=np.concatenate([a['p'] for a in more['far'].values() if len(a['p'])]).astype(float) if more['far'] else np.zeros((0,3))
        d=max(np.hypot(P[:,0],P[:,2]).max(), np.hypot(far[:,0],far[:,2]).max() if len(far) else 0); q=P[:,[0,2]]+M; ute=((q[:,0]<x0)|(q[:,0]>x1)|(q[:,1]<z0)|(q[:,1]>z1)).sum()
        near=sum(len(a['i']) for a in meshes.values()); f=sum(len(a['i']) for a in (more['far'] or {}).values())
        kvar=st.far-d; bad=[t for t,b in (('LANGT FRAN MITTEN',d>=45),('UTANFOR RUTAN %d'%ute,ute>0),('BYTER NARA %.0f'%kvar,kvar<45),('FOR MANGA NARA',near>15000),('FOR MANGA PA HALL',f>1000),('FARG over 4',any(a['c'][:,:3].max()>4.0 for a in meshes.values() if len(a['c'])))) if b]; fel+=len(bad)
        print('%-13s nara %6d hall %5d langst %.1f byter tidigast %.0f m fran yttersta'%(name,near,f,d,kvar),*bad)
print('fel',fel)
