import sys, importlib.util
from pathlib import Path
from statistics import median, mean, stdev
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('pp', sys.argv[1]); pp = importlib.util.module_from_spec(spec); spec.loader.exec_module(pp)
tot = lambda w: sum(w['stages'].values()); ch = lambda w: (w.get('machine') or {}).get('chain_us') or 0
def lag(v): v = sorted(v); k = max(2, len(v)//2); return mean(v[:k])   # medel av den lugnare halvan
D = {}; ordn = []
for d in sorted(Path(sys.argv[2]).glob('spel-*')):
    for _, s in pp.sessions([d]):
        for p, w in pp.places(s): D.setdefault((d.name[5:], p), []).append(w); ordn.append(p) if p not in ordn else None
NAMN = dict(a.split('=') for a in sys.argv[4:]); SAM = {}
for par in sys.argv[3].split(','):
    a, b = par.split(':'); print('==', a, 'mot', b, '(per varv: medel av den lugnare halvan av fönstren)'); alla = []
    for p in ordn:
        df = []
        for r in range(1, 5):
            x, y = D.get((f'{a}-{r}', p)), D.get((f'{b}-{r}', p))
            if x and y: df.append(lag(map(tot, x))-lag(map(tot, y)))
        if not df: continue
        ga = [pp.card(w) for r in range(1, 5) for w in D.get((f'{a}-{r}', p), []) if pp.card(w)]; gb = [pp.card(w) for r in range(1, 5) for w in D.get((f'{b}-{r}', p), []) if pp.card(w)]
        ka, kb = (pp.halves(pp.mean(ga)) if ga else (0, 0)), (pp.halves(pp.mean(gb)) if gb else (0, 0))
        n = next((v for k, v in NAMN.items() if p.startswith(k)), p[:26]); m = median(df); alla.append(m)
        print(f'  {n:26} median {m:+.2f}  medel {mean(df):+.2f} ± {stdev(df)/len(df)**.5 if len(df)>1 else 0:.2f}  varv {[round(v,2) for v in df]}  grafikkort {sum(ka)-sum(kb):+.3f}')
    print(f'  alla platser: median {median(alla):+.2f}, medel {mean(alla):+.2f}')
