"""Raderna till PLACES i what_stands_by_the_wall_leaves_the_houses_as_they_are (tests.rs). Kors nar formen ar klar."""
from rot import HERE, IN, ROOT, TEX, UT
import sys, math
sys.dont_write_bytecode=True; sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets
for st in streets.SOUTH_WALL:
    tak={1:0,2:0}; nara={1:0,2:0}; hall={1:0,2:0}
    for h,c,meshes,_,_,tents,*_,more in fronts.build(st):
        for stad in (1,2):
            if c&stad: tak[stad]+=len(tents); nara[stad]+=sum(len(a['i']) for a in meshes.values()); hall[stad]+=sum(len(a['i']) for a in (more['far'] or {}).values())
    print('        ("%s", "%s", %d, %s),'%(st.name,list(st.houses)[0],tak[2],f"{int(math.floor(min(nara.values())*.75/500)*500):_}"), '//' if tak[1]==tak[2] and max(nara.values())<=15000 and max(hall.values())<=1000 else '// FEL', tak, nara, hall)
