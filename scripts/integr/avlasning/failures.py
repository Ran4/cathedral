import re,sys
for f in sys.argv[1:]:
    t=open(f,errors='replace').read(); s=set()
    for m in re.finditer(r'(?ms)^failures:\n((?:    \S+\n)+)',t): s|=set(m[1].split())
    r=re.findall(r'(?m)^test result: (\w+)\. (\d+) passed; (\d+) failed',t); print(f.split('/')[-1],'failures-listan',len(s),'| summa passed',sum(int(a[1]) for a in r),'failed',sum(int(a[2]) for a in r)); print('  ','\n   '.join(sorted(s)))
