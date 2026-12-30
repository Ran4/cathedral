from rot import HERE, IN, ROOT, TEX, UT
import sys, json
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/gator',ROOT+'/scripts/tally']
import numpy as np
import importlib.util
sp=importlib.util.spec_from_file_location('gg',ROOT+'/scripts/gator/gator.py'); g=importlib.util.module_from_spec(sp); sp.loader.exec_module(g)
import streets
H={b['id']:b for b in json.load(open(ROOT+'/lore/places/ombreval_buildings.json'))['buildings']}
BILD=np.array((1.037,0.995,0.909)); BL=np.array((3.35,3.35,3.25))
def F(h): return 3.5*np.array(g.look(H[h])['stone'])*BILD/BL
print('spelets sten delat med Blenders, rod gron bla, ljus, gulhet (rod/bla)')
for namn,h in [('tally kyrkans gard','omb_f0293'),('tally kyrkans gard','omb_f0290')]+[(s.name,list(s.own)[0]) for s in (*streets.SOUTH_WALL,*streets.NORTH_WALL)]:
    f=F(h); print('%-20s %s  %s  ljus %.2f gulhet %.2f'%(namn,h,f.round(2).tolist(),f@np.array((.2126,.7152,.0722)),f[0]/f[2]))
print('bilds rattning for tally', (np.array((1.22,1.32,1.49))/np.array((1.52,1.42,1.24))).round(2), 'motsvarar gulhet', round(1.52/1.22*1.49/1.24,2))
