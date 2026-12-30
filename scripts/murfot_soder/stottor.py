from rot import HERE, IN, ROOT, TEX, UT
import sys, json
import numpy as np
sys.dont_write_bytecode=True
sys.path[:0]=[ROOT+'/scripts/tally']
import wallfoot as w, wallfoot_south as ws
plan=json.load(open(ROOT+'/lore/places/ombreval_buildings.json')); B={b['id']:b for b in plan['buildings']}
c,way,_,into=w.side_of(6)
for u,h,high,n in ws.SHORES:
    q=np.array(B[h]['polygon'],float); L=[]
    for e in range(len(q)):
        a,b=q[e],q[(e+1)%len(q)]; ua,ub=(a-c)@way,(b-c)@way; da,db=(a-c)@into-1.6,(b-c)@into-1.6
        if (ua-u)*(ub-u)<0: t=(u-ua)/(ub-ua); L.append((da+(db-da)*t,e,t*np.hypot(*(b-a)),np.hypot(*(b-a))))
    d,e,at,long=min(L); print(h,'u',u,'vagg',e,'%.2f m in pa vaggen av %.2f'%(at,long),'avstand till muren %.2f'%d,'stottan %.2f m hog'%high,{k:v for k,v in B[h].items() if k not in('polygon',)} if n==ws.SHORES[0][3] or h=='omb_f0252' else '')
