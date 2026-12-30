"""Hinder som star i gatornas band (det som alltid ar gatsten): band.py. Laser hinder-55-soder-form.tsv och kontroll/ytor.py:s gator."""
from rot import HERE, IN, ROOT, TEX, UT
import re, numpy as np, json
kod=open(HERE+'/ytor.py').read(); a=kod.index('plan=json.load'); b=kod.index('def seg('); exec(kod[a:b])
def seg(P,a,b):
    e=b-a; t=np.clip((P-a)@e/(e@e),0,1); return np.hypot(*(P-a-t[:,None]*e).T)
n=0
for rad in open(IN+'/hinder-55-soder-form.tsv').read().splitlines()[1:]:
    namn,stad,hojd,horn=rad.split('\t')
    if stad!='klattrande': continue
    r=np.array([list(map(float,p.split(','))) for p in horn.split()]); P=np.concatenate([x+(y-x)*np.linspace(0,1,9)[:,None] for x,y in zip(r,np.roll(r,-1,0))])
    best=min(((seg(P,a,b).min()-h,rid) for rid,a,b,h in B),key=lambda x:x[0])
    if best[0]<.25: n+=best[0]<0; print('%-13s hojd %s vid %s  %.2f m fran bandet %s'%(namn,hojd,r.mean(0).round(1).tolist(),best[0],best[1]))
print('i bandet',n)
