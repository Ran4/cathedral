"""Mäter minnet och taket medan jobbet går. matare.py UTMAPP PID, eller matare.py --summera UTMAPP.

Skriver minne.tsv en gång i sekunden. Är mindre än 2 GB ledigt tre gånger i rad avslutas jobbet med TERM,
för minnet delas med användaren och åtta sessioner.
"""
import os, shutil, signal, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from kor_prov import UNIT, ledigt

GOLV = 2.0
# Orkestratorn 2026-12-25: disken får inte gå under 29 GB medan 45 byggs och mäts. Då avslutas jobbet, med lite marginal.
DISKGOLV = 29.2e9
DISKGOLV_46 = 28.0e9  # orkestratorn 2026-12-25 12:31, bara för 46


def summera(work):
    rader = [r.split('\t') for r in (work/'minne.tsv').read_text().splitlines()[1:]]
    etapper = {}
    for r in rader:
        if len(r) == 7:
            etapper.setdefault(r[1], []).append([float(v) for v in (r[0], *r[2:])])
    lagst = 1e9
    for namn, v in etapper.items():
        tid = max(v[-1][0]-v[0][0], 0.001)
        lagst = min(lagst, min(x[1] for x in v))
        print(f'M2_MINNE {namn} s={tid:.0f} ledigt_minst={min(x[1] for x in v):.1f} jobbet_mest={max(x[2] for x in v):.1f} '
              f'växling_mest={max(x[3] for x in v):.1f} kärnor={(v[-1][4]-v[0][4])/tid:.2f} tak={sorted({int(x[5]) for x in v})}', flush=True)
    if etapper:
        print(f'M2_MINNE_LAGST {lagst:.1f} GB', 'räcker för fler trådar' if lagst >= 6 else 'höj inte antalet trådar', flush=True)


def slakt(pid):
    """Allt som jobbet har startat, med starttiden så att ett återanvänt nummer inte träffas. Aldrig mätaren själv."""
    barn, start = {}, {}
    for p in Path('/proc').glob('[0-9]*/stat'):
        try:
            f = p.read_text().rpartition(')')[2].split()
        except OSError:
            continue
        barn.setdefault(int(f[1]), []).append(int(p.parent.name))
        start[int(p.parent.name)] = f[19]
    ut, kvar = [], [pid]
    while kvar:
        for b in barn.get(kvar.pop(), []):
            if b != os.getpid():
                ut.append((b, start[b])); kvar.append(b)
    return ut


def lever(b):
    try:
        f = Path(f'/proc/{b[0]}/stat').read_text().rpartition(')')[2].split()
        return f[19] == b[1] and f[0] != 'Z'
    except OSError:
        return False


def avsluta(pid):
    """Jobbet och allt under det. TERM till bara jobbet räcker inte: spelet låg kvar på 5 GB under timeout (2026-12-29 07:14)."""
    allt = slakt(pid)
    os.kill(pid, signal.SIGTERM)
    for b in reversed(allt):
        if lever(b):
            os.kill(b[0], signal.SIGTERM)
    for _ in range(20):
        if not any(map(lever, allt)):
            break
        time.sleep(0.5)
    for b in allt:
        if lever(b):
            os.kill(b[0], signal.SIGKILL)
    print(f'M2_VAKT avslutade jobbet och {len(allt)} processer under det, {sum(map(lever, allt))} lever', flush=True)


def mat(work, pid):
    lagt = 0
    vaktad = True  # alla jobb, från och med 47: förut gällde vakten bara dem som hette 45 och 46
    golv = DISKGOLV_46 if work.name.startswith(('s46', 'measure-46', 'game-0-46')) else DISKGOLV
    if work.name == 's46c-hela-sviten':
        golv = 26.8e9  # orkestratorn 2026-12-25 15:0x (791), bara det jobbet
    if work.name == 's46d-hela-sviten':
        golv = 25.5e9  # orkestratorn 2026-12-25 15:5x, bara det jobbet
    if work.name in ('game-0-46d-b-prova', 'game-0-46d-c-ox'):
        golv = 26.0e9  # orkestratorn 2026-12-25 15:5x, sista gången golvet sänks
    minst = None
    with (work/'minne.tsv').open('x') as ut:
        print('tid', 'etapp', 'ledigt_gb', 'jobbet_gb', 'vaxling_gb', 'cpu_s', 'tak', sep='\t', file=ut)
        while True:
            try:
                etapp = (work/'etapper.tsv').read_text().splitlines()[-1].split('\t')[1]
            except (OSError, IndexError):
                etapp = 'start'
            anon = int(next(r for r in (UNIT/'memory.stat').read_text().splitlines() if r.startswith('anon ')).split()[1])/2**30
            vaxling = int((UNIT/'memory.swap.current').read_text())/2**30
            cpu = int((UNIT/'cpu.stat').read_text().split()[1])/1e6
            fritt = ledigt()
            print(f'{time.time():.1f}', etapp, f'{fritt:.2f}', f'{anon:.2f}', f'{vaxling:.2f}', f'{cpu:.2f}',
                  (UNIT/'cpu.max').read_text().split()[0], sep='\t', file=ut, flush=True)
            if vaktad:
                disk = shutil.disk_usage(work).free
                if minst is None or disk < minst:
                    minst = disk
                    (work/'disk-minst.txt').write_text(f'{disk} {etapp} {time.strftime("%H:%M:%S")}\n')
                if disk < golv:
                    print(f'M2_DISK_STOPP {disk} byte ledigt under {etapp}, jobbet avslutas', flush=True)
                    avsluta(pid)
                    return
            lagt = lagt+1 if fritt < GOLV else 0
            if lagt == 3:
                print(f'M2_MINNE_STOPP {fritt:.1f} GB ledigt, jobbet avslutas', flush=True)
                avsluta(pid)
                return
            time.sleep(1)


if __name__ == '__main__':
    if sys.argv[1] == '--summera':
        summera(Path(sys.argv[2]))
    else:
        mat(Path(sys.argv[1]), int(sys.argv[2]))
