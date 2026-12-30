"""Talen i Rules for en gata, raknade ur den packade filen med provens egna regler."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys, json, numpy as np
sys.path.insert(0,str(PROV))
import packlas
ROOT=packlas.ROOT; HAIR=0.02
B={b['id']:b for b in json.load(open(ROOT/'lore/places/ombreval_buildings.json'))['buildings']}
for g in sys.argv[1:]:
    q=packlas.read(ROOT/f'assets/places/{g}.bin'); fr=q['fronts']; mid=q['middle']
    print(g,'walls',q['width']/2,'carts',q['carts'],'change',q['change'])
    panes=sum(len(f['panes']) for f in fr); joists=0; near=0; tiles=0; tri=[0,0]
    for f in fr:
        below=np.zeros(5)
        for s in f['storeys']:
            before=below[4] if (below[:2]==s[:2]).all() else 0.
            joists+=s[4]-before>0.05; below=s
        if f['kind']=='House' and not len(f['storeys']): joists+=sum(t[6]>0 for t in f['tents'])
        if f['cities']&2: tri[0]+=sum(len(b['i']) for b in f['near']); tri[1]+=sum(len(b['i']) for b in f['far'])
        if f['kind']=='House': tiles+=sum(len(b['p']) for b in f['near'] if b['name']=='tile')
    own=[f for f in fr if f['kind'] in('House','Ground')]
    def rel(by,p): d=p-by['middle']; o=by['out']; a=np.array((-o[1],o[0])); return d@a,d@o
    def span(f,by):
        p=np.concatenate([b['p'] for b in f['near']])[:,[0,2]]+mid; u,_=rel(by,p); return u.min(),u.max()
    for f in own:
        for o in own:
            if o['house']==f['house'] or f['out']@o['out']<0.99 or abs(rel(f,o['middle'][None])[1][0])>1.5: continue
            a0,a1=span(f,f); u,_=rel(f,np.array(B[o['house']]['polygon'],float)); b0,b1=u.min(),u.max()
            if not(a1<b0+HAIR or b1<a0+HAIR): print('GAR IN I GRANNEN',f['house'],o['house'],a0,a1,b0,b1)
            c0,c1=span(o,f)
            if not(a1<c0+HAIR or c1<a0+HAIR): print('MOTER',f['house'],o['house'],a0,a1,c0,c1)
            near+=max(c0-a1,a0-c1)<0.5
    hus={f['house']:(f['edge'],sum(t[6]>0 for t in f['tents'])) for f in fr if f['kind']=='House'}
    print('panes',panes,'joists',int(joists),'near',int(near),'tiles hogst',tiles,'trianglar',tri,'hus',hus,'broad',sum(v[1]==2 for v in hus.values()))
    print('delar',[(f['house'],f['kind']) for f in fr if f['kind']!='House'])
