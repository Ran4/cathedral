"""De riktiga hindren i formen mot gangnaten: hinder.py STRACKA..."""
import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
import sys, json
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally',HERE]
import plan55 as q
import fronts, streets
from fronts import LEVEL,TERRACES
names=[a for a in sys.argv[1:]] or [s.name for s in streets.NORTH_WALL]
q.A.clear(); tot=0; sizes={}
for name in names:
    st=streets.STREETS[name]
    for h,cities,*_,more in fronts.build(st):
        rows=[t for t in more.get('told',()) if t[0]=='thing']
        for t in rows:
            ring=np.array(t[3:],float).reshape(-1,2)+np.array(st.middle)
            q.A.append((name+(' L' if cities&LEVEL else ' T'),'hinder','%.1f;%.1f h %.1f'%(*ring.mean(0),t[2]),[ring])); tot+=1
print(tot,'hinder'); q.check()
