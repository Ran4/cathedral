import re,sys
t=open(sys.argv[1],errors='replace').read(); rod=sorted(set(re.findall(r'(?m)^test (\S+) \.\.\. FAILED',t))); print(len(rod),'röda')
for n in rod:
    m=re.search(r"thread '"+re.escape(n)+r"' \(\d+\) panicked at ([^\n]+):\n(.*?)(?=\nstack backtrace|\nnote: run with)",t,re.S)
    print('##',n); print('   ',m[1] if m else '?'); print('   ',(m[2] if m else '').strip()[:int(sys.argv[2])].replace('\n','\n    '))
