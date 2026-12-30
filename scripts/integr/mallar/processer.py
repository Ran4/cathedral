"""De fem processer som tar mest processor bredvid spelet, var tionde sekund. processer.py UTFIL JOBBETS_PID"""
import os, sys, time
ut, jobb = sys.argv[1], int(sys.argv[2]); hz = os.sysconf('SC_CLK_TCK'); egen = os.getpid()
def las():
    p = {}
    for d in os.listdir('/proc'):
        if d.isdigit():
            try: s = open(f'/proc/{d}/stat').read()
            except OSError: continue
            namn = s[s.index('(')+1:s.rindex(')')]; f = s[s.rindex(')')+2:].split()
            p[int(d)] = (namn, int(f[1]), int(f[11])+int(f[12]))
    return p
fore, t0 = las(), time.monotonic()
with open(ut, 'w') as f:
    f.write('tid\tandras_karnor\tde_fem_storsta\n')
    while os.path.exists(f'/proc/{jobb}'):
        time.sleep(10); nu, t1 = las(), time.monotonic(); r = []
        for pid, (namn, far, tid) in nu.items():
            if pid == egen or namn == 'cathedralbevy': continue
            d = (tid-(fore[pid][2] if pid in fore and fore[pid][0] == namn else 0))/hz/(t1-t0)
            if d > .02: r.append((d, namn, pid, far))
        r.sort(reverse=True)
        f.write(time.strftime('%H:%M:%S')+'\t%.2f\t' % sum(x[0] for x in r)+', '.join('%s(%d)<-%s(%d) %.2f' % (n, p, nu.get(q, ('?',))[0], q, d) for d, n, p, q in r[:5])+'\n'); f.flush()
        fore, t0 = nu, t1
