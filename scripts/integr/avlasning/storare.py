"""Vilka som störde en mätning: summerar processer.tsv."""
import sys, re, collections
for f in sys.argv[1:]:
    c = collections.Counter(); n = 0; hog = 0
    for l in open(f).read().splitlines()[1:]:
        t, k, r = (l.split('\t')+[''])[:3]; n += 1; hog += float(k) >= 2
        for m in re.finditer(r'([^,()]+)\((\d+)\)<-([^(]+)\((\d+)\) ([\d.]+)', r): c[f'{m[1].strip()} <- {m[3]}({m[4]})'] += float(m[5])/6
    print(f.split('/')[-2], f'{n} prov, {hog} med minst 2 kärnor hos andra; kärnminuter:', ', '.join(f'{a} {b:.1f}' for a, b in c.most_common(8)))
