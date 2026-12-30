"""Speglar Layout::clerks: hur manga som sitter uppe sent nar ingen bor nagonstans, per gata, med gamla och nya regeln."""
from pathlib import Path as _P
PROV=_P(__file__).resolve().parent; TALLY=PROV.parent; UT=PROV/'ut'; UT.mkdir(exist_ok=True)
import sys,re; sys.path.insert(0,str(PROV))
import packlas, numpy as np
from pathlib import Path
src=(packlas.ROOT/'src/city/fronts.rs').read_text()
files=re.findall(r'file: "([a-z0-9_]+)"',src.split('static STREETS')[1].split('static YARDS')[0])+[a for a in sys.argv[1:]]
def rows(q):
    sides=[[],[]]; first=None
    for f in q['fronts']:
        if first is None: first=f['out']
        row=sides[int(first@f['out']< -0.3)]
        at=next((h for h in row if h['house']==f['house'] and h['edge']==f['edge']),None)
        if at is None: at=dict(house=f['house'],edge=f['edge'],g=0,win=0); row.append(at)
        if f['kind']=='House': at['g']+=len(f['tents'])
        if f['kind']!='Way': at['win']+=sum(p[5]>=0 and (p[1]+p[3]/2)/3.15>=1 for p in f['panes'])
    return sides
def old(row):
    dark=0; lit=[]
    for h in reversed(row):
        dark+=h['g']
        if dark<3 or not h['win']: continue
        dark=0; lit.append(h['house'])
    return lit
def new(row):
    dark=0; lit=[]; spare=None; since=0
    for h in reversed(row):
        dark+=h['g']; since+=h['g']
        if dark>=3:
            if h['win']: lit.append(h['house']); dark=0; spare=None; continue
            if spare: lit.append(spare); dark=since; spare=None
        elif h['win']: spare=h['house']; since=0
    return lit
def darkest(row,lit):
    most=d=0
    for h in row:
        d+=h['g']
        if h['house'] in lit: d=0
        most=max(most,d)
    return most
tot=[0,0]
for g in files:
    a=[]
    for row in rows(packlas.read(packlas.ROOT/f'assets/places/{g}.bin')):
        o,n=old(row),new(row); tot[0]+=len(o); tot[1]+=len(n); a.append((len(o),len(n),darkest(row,o),darkest(row,n)))
        if o!=n or g in sys.argv[1:]: print('  ',g,[(h['house'],h['g'],h['win']) for h in row],'gamla',o,'nya',n)
    print(g,a)
print('summa gamla, nya',tot)
