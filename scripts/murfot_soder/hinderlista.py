"""Hindren vid murens fot i soder, vaster och nordvast, for folk: hinderlista.py > hinder-55-soder-form.tsv
Ur formen sjalv, samma rader som packas till assets/places/wall_*.tsv. KORS INTE medan en matning gar."""
from rot import HERE, IN, ROOT, TEX, UT
import sys
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import fronts, streets
from fronts import LEVEL, TERRACES
print('stracka\tstad\thojd_over_marken_m\thorn (x,z)')
antal={}
for st in streets.SOUTH_WALL:
    M=np.array(st.middle,float)
    for h,cities,*_,more in fronts.build(st):
        for t in more.get('told',()):
            if t[0]!='thing': continue
            ring=np.array(t[3:],float).reshape(-1,2)+M
            stad='bada' if cities&LEVEL and cities&TERRACES else 'platt' if cities&LEVEL else 'klattrande'
            antal[(st.name,stad)]=antal.get((st.name,stad),0)+1
            print(st.name,stad,'%.2f'%t[2],' '.join('%.2f,%.2f'%tuple(p) for p in ring),sep='\t')
print('rader',sum(antal.values()),antal,file=sys.stderr)
