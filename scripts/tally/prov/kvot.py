from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import numpy as np,sys
from PIL import Image
n=str(UT)+'/'; p=sys.argv[1]
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)
for v in ('bellstand','langs'):
    for sun in ('noon','grey','evening'):
        try: a,b=[lin(np.asarray(Image.open(n+'%s-%s/%s-terraces-%s.png'%(p,k,v,sun)).convert('RGB'),float)/255) for k in ('no','yes')]
        except FileNotFoundError: continue
        d=np.abs(a-b).max(-1)>.004; A,B=a@(.2126,.7152,.0722),b@(.2126,.7152,.0722); h,w=d.shape; out=[]
        for x in range(8):
            m=np.zeros_like(d); m[:,x*w//8:(x+1)*w//8]=1; m&=d
            if m.sum()>1500: out.append('%d: %.2f'%(x,B[m].mean()/A[m].mean()))
        print(v,sun,'alla %.2f'%(B[d].mean()/A[d].mean()),'farg',(b[d].mean(0)/a[d].mean(0)).round(2),*out)
