import os as _os
HERE = _os.path.dirname(_os.path.abspath(__file__))
ROOT = _os.path.dirname(_os.path.dirname(HERE))
_os.makedirs(HERE + '/ut', exist_ok=True)
import json, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
sys.path.insert(0,HERE)
from strip import P,N,C,RING,nodes,edges,H,R
F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',13); FS=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',10)
homes=json.loads((R/'assets/world/homes.json').read_text())['homes']
TR={}
for f in (R/'lore/characters').glob('*/*.json'):
    try: d=json.loads(f.read_text())
    except Exception: continue
    TR[f.name.split('_')[0]]=(f.parent.name,d.get('name') or f.stem.split('_',1)[-1])
def draw(name, x0,x1,z0,z1,S=8,flip=False,extra=None):
    # screen: right = -z for north (z falls to the right), up = +x
    W,Hh=(int((x1-x0)*S),int((z1-z0)*S)) if flip else (int((z1-z0)*S),int((x1-x0)*S))
    im=Image.new('RGB',(W,Hh),(236,228,212)); d=ImageDraw.Draw(im)
    T=(lambda x,z:((x1-x)*S,(z-z0)*S)) if flip else (lambda x,z:((z1-z)*S,(x1-x)*S))
    for a in range(int(z0)//10*10,int(z1)+10,10): d.line([T(x0,a),T(x1,a)],fill=(214,206,190)); d.text(((2,T(x0,a)[1]) if flip else (T(x0,a)[0]+2,Hh-14)),str(a),fill=(120,110,100),font=FS)
    for a in range(int(x0)//10*10,int(x1)+10,10): d.line([T(a,z0),T(a,z1)],fill=(214,206,190)); d.text(((T(a,z0)[0]+2,Hh-14) if flip else (2,T(a,z0)[1])),str(a),fill=(120,110,100),font=FS)
    for r in P['roads']:
        q=[T(*p) for p in r['points']]; d.line(q,fill=(206,200,196),width=int(r['width_m']*S),joint='curve')
    for i,j,w in edges:
        a,b=nodes[i],nodes[j]
        if max(a[0],b[0])<x0 or min(a[0],b[0])>x1 or max(a[1],b[1])<z0 or min(a[1],b[1])>z1: continue
        d.line([T(*a),T(*b)],fill=(90,140,200) if w>=3 else (130,170,120),width=2 if w>=3 else 1)
    for c in C:
        q=[T(*p) for p in c]
        if any(-50<u<W+50 and -50<v<Hh+50 for u,v in q): d.polygon(q,fill=(196,168,150),outline=(150,120,100))
    for h in H:
        q=[T(*p) for p in h['polygon']]
        if any(-50<u<W+50 and -50<v<Hh+50 for u,v in q):
            d.polygon(q,fill=(150,112,86),outline=(90,60,40)); m=np.mean(q,0); t=h['id'].replace('omb_','').replace('named_','')
            d.text((m[0]-18,m[1]-12),t[:14],fill='white',font=FS); d.text((m[0]-18,m[1]),str(h['levels'])+' '+h['material'][:6]+' '+h['use'][:6],fill='white',font=FS)
    for q in N['doors']:
        p=nodes[q['node']]; u,v=T(*p); d.ellipse([u-3,v-3,u+3,v+3],fill=(200,60,30))
    for r in N['resident_places']['patches']:
        for s in r['spots']:
            u,v=T(*s['xz']); d.rectangle([u-1,v-1,u+1,v+1],fill=(150,60,160))
    seen={}
    for who,h in homes.items():
        u,v=T(*h['point'])
        if 0<=u<W and 0<=v<Hh:
            k=seen.get(h['building'],0); seen[h['building']]=k+1
            d.text((u+4,v+4+11*k),who+' '+' '.join(TR.get(who,('?','?')))[:26],fill=(20,40,140),font=FS)
    a=[T(*p) for p in RING]; d.line(a+[a[0]],fill=(40,40,40),width=int(3.2*S))
    if extra: extra(d,T,S)
    im.save(name); print(name,im.size)
if __name__=='__main__':
    draw(HERE+'/ut/n1.png',285,360,-20,205); draw(HERE+'/ut/n2.png',285,360,-245,-15); draw(HERE+'/ut/n3.png',265,360,-476,-240)
    draw(HERE+'/ut/o1.png',95,335,-478,-385,flip=True); draw(HERE+'/ut/o2.png',-125,115,-478,-385,flip=True); draw(HERE+'/ut/o3.png',-320,-105,-478,-385,flip=True); draw(HERE+'/ut/om.png',215,310,-345,-95,S=7)
