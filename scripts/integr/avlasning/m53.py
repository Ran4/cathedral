import sys, importlib.util
from pathlib import Path
from statistics import median, mean, stdev
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('pp', sys.argv[1]); pp = importlib.util.module_from_spec(spec); spec.loader.exec_module(pp)
tot = lambda w: sum(w['stages'].values()); ch = lambda w: (w.get('machine') or {}).get('chain_us') or 0
andra = lambda w: (w.get('machine') or {}).get('cores_of_others')
TAK = 2.0   # ett fönster räknas bara när andra program tar mindre än så många kärnor
def lag(v): return median(v)
D = {}; ordn = []; ALLA = [0, 0]
for d in sorted(Path(sys.argv[2]).glob('spel-*')):
    for _, s in pp.sessions([d]):
        for p, w in pp.places(s):
            ordn.append(p) if p not in ordn else None; ALLA[0] += 1
            if andra(w) is None or andra(w) < TAK: D.setdefault((d.name[5:], p), []).append(w)
            else: ALLA[1] += 1
print(f'{ALLA[0]} fönster, {ALLA[1]} bortsållade för att andra tog minst {TAK:.0f} kärnor')
NAMN = dict(a.split('=') for a in sys.argv[4:]); SAM = {}
for par in sys.argv[3].split(','):
    a, b = par.split(':'); print('==', a, 'mot', b, '(per varv: median av de lugna fönstren)'); alla = []
    for p in ordn:
        df = []
        for r in range(1, 10):
            x, y = D.get((f'{a}-{r}', p)), D.get((f'{b}-{r}', p))
            if x and y and len(x) >= 3 and len(y) >= 3: df.append(lag(map(tot, x))-lag(map(tot, y)))
        if not df: continue
        ga = [pp.card(w) for r in range(1, 10) for w in D.get((f'{a}-{r}', p), []) if pp.card(w)]; gb = [pp.card(w) for r in range(1, 10) for w in D.get((f'{b}-{r}', p), []) if pp.card(w)]
        ka, kb = (pp.halves(pp.mean(ga)) if ga else (0, 0)), (pp.halves(pp.mean(gb)) if gb else (0, 0))
        n = next((v for k, v in NAMN.items() if p.startswith(k)), p[:26]); m = median(df); alla.append(m)
        print(f'  {n:26} median {m:+.2f}  medel {mean(df):+.2f} ± {stdev(df)/len(df)**.5 if len(df)>1 else 0:.2f}  varv {[round(v,2) for v in df]}  grafikkort {sum(ka)-sum(kb):+.3f}')
    print(f'  alla platser: median {median(alla):+.2f}, medel {mean(alla):+.2f}')
