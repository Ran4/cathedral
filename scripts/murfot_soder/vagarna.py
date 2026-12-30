from rot import HERE, IN, ROOT, TEX, UT
import sys, re, json; sys.dont_write_bytecode=True; sys.path[:0]=[ROOT+'/scripts/tally']
import numpy as np, fronts, streets
V=json.loads('''[["wall_river",[[-335.8,-38.2],[-343.2,-37.6]],[-339.2,-42.5]],["wall_slips",[[318,290.6],[328.9,291.5],[330.1,290.4]],[321.3,296.4]],["wall_slips",[[319,278.4],[325,279],[330.4,285.9]],[322.3,284.3]],["wall_slips",[[320,266.3],[331.3,267.2],[332.1,266.2]],[323.3,272.3]],["wall_sacks",[[322.7,235.2],[334.1,235.9],[334.7,235.4]],[326.4,241.2]],["wall_sacks",[[323.7,223],[334.7,223.9],[335.8,223]],[327.4,229]],["wall_corner",[[-320.9,303.3],[-328.9,304.6]],[-326.5,297.9]],["wall_byre",[[-328.3,176.5],[-337,177],[-337.3,176.8]],[-334,171.1]],["wall_stair",[[288,325.9],[287.8,331.6],[281.9,332.8],[280.7,334.3]],[282.5,329.9]]]''')
def hits(q,ring,HALF=.352):
    e=np.roll(ring,-1,0)-ring
    for v in [(-y,x) for x,y in e]+[(1,0),(0,1)]:
        v=np.array(v,float); reach=HALF*(abs(v[0])+abs(v[1])); a=ring@v-q@v
        if not (a.min()<reach and a.max()>-reach): return False
    return True
fel=0; cache={}
for name,way,fence in V:
    st=streets.STREETS[name]; cache.setdefault(name,fronts.build(st))
    for city in (1,2):
        rings=[np.array(t[3:],float).reshape(-1,2)+np.array(st.middle) for h,c,*_,more in cache[name] if c&city for t in more.get('told',()) if t[0]=='thing']
        for a,b in zip(way,way[1:]):
            for i in range(101):
                q=np.array(a)+(np.array(b)-np.array(a))*i/100
                if any(hits(q,r) for r in rings): fel+=1; print('I VAGEN',name,city,q.round(2)); break
        if not any(hits(np.array(fence),r) for r in rings): fel+=1; print('MOTFALL FRITT',name,city,fence)
print('fel',fel)
