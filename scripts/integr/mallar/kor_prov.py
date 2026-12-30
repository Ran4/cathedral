"""Kör namngivna prov i så många trådar som taket tillåter och läser utfallet.

Ett prov som faller, eller aldrig svarar, körs om för sig i en tråd. Blir det grönt då är det ett fel i
provet: det tål inte att köras samtidigt med andra. Det får utfallet ok-ensam, räknas inte som grönt
och listas som M2_SAMTIDIGT. Prov utan svar, för att processen dog, får samma utfall men listas i en rad.
"""
import os, re, sys, time
from pathlib import Path
# Med -I ligger skriptets egen mapp inte på sökvägen.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from las_prov import las

UNIT = Path('/sys/fs/cgroup/system.slice/cathedral-alibi-build.service')
TAK = {40000, 800000, 1600000}
# Orkestratorn 2026-12-22: högst 8 tills minnet är mätt. Minst 6 GB ska vara ledigt hela tiden.
PROVSPEL = b'/home/ran/tmp/cathedralbevy/provspel/program/cathedralbevy'


def spelar():
    """Användarens provspel, som är till för användaren och delar processor med proven."""
    for p in Path('/proc').glob('[0-9]*/cmdline'):
        try:
            a = p.read_bytes().split(b'\0')[0]
            if a == PROVSPEL or a.endswith((b'target/release/cathedralbevy', b'target/debug/cathedralbevy')):  # även användarens vanliga spel (2026-12-25)
                return True
        except OSError:
            pass
    return False


def spelko():
    """Går ett game-jobb bredvid i tjänsten? Det delar taket på åtta trådar med oss."""
    return any(not (p/'result.json').exists() for p in Path('/home/ran/src/rust/cathedralbevy/logs/capped_verification/claimed').glob('game-*'))


# Högst 8, och högst 6 medan användaren provspelar eller ett game-jobb går bredvid (orkestratorn 2026-12-22 och 2026-12-23 21:44).
MAX_TRADAR = 6 if spelar() or spelko() else 16  # 16 på natten (orkestratorn 2026-12-26 00:40); på dagen håller taket 8
# Aldrig fler trådar än kärnor tjänsten får använda. Orkestratorn 2026-12-23 23:20: högst 4 till 01:20, datorn är överbelastad.
MAX_TRADAR = min(MAX_TRADAR, len(os.sched_getaffinity(0)))


def ledigt():
    kb = int(re.search(r'(?m)^MemAvailable:\s+(\d+) kB$', Path('/proc/meminfo').read_text())[1])
    return kb/2**20


def tradar():
    """Trådar efter taket just nu och ledigt minne i GB."""
    kvot, period = map(int, (UNIT/'cpu.max').read_text().split())
    assert kvot in TAK and period == 100000, (kvot, period)
    fritt = ledigt()
    n = max(1, min(MAX_TRADAR, kvot//period))
    if fritt < 6:
        n = 1
    elif fritt < 10:
        n = min(n, 4)
    return n, fritt


def kor(starta, k, mode, namn, extra=(), bra=('ok',)):
    """starta(mode, opts) ger (slutkod, logg). Svaret har status, orsak, avsnitt, fel, samtidiga och loggar."""
    assert namn and len(namn) == len(set(namn))

    def en(mode, n):
        kod, logg = starta(mode, [f'--test-threads={n}', '--exact', '--show-output', *extra, '--format', 'pretty', *urval])
        svar = las(logg)
        s = svar[0] if len(svar) == 1 else dict(status={}, orsak={}, avsnitt={}, fel=[f'{len(svar)} provprogram i loggen'])
        fel = list(s['fel'])
        okanda = sorted(set(s['status'])-set(urval))
        if okanda:
            fel.append(f'okända prov i loggen: {okanda[:20]}')
        if (kod != 0) != any(s['status'].get(x) not in bra for x in urval):
            fel.append(f'slutkoden {kod} stämmer inte med utfallet')
        if fel:
            slut = [r for r in logg.splitlines() if 'overflowed its stack' in r]+[r for r in logg.splitlines() if r.strip()][-4:]
            fel.append('sist i loggen: '+' ⏎ '.join(r[:200] for r in slut))
        print('M2_RETURN', k, mode, kod, 'trådar', n, flush=True)
        return s, fel, logg

    urval = list(namn)
    n, fritt = tradar()
    print('M2_TRADAR', k, mode, n, f'ledigt {fritt:.1f} GB', flush=True)
    s, fel, logg = en(mode, n)
    status = {x: s['status'].get(x, 'SAKNAS') for x in namn}
    orsak = {x: s['orsak'].get(x, 'inget svar i loggen') for x in namn if status[x] not in bra}
    avsnitt, loggar, samtidiga = dict(s['avsnitt']), [logg], []
    kvar = [x for x in namn if status[x] not in bra]
    if kvar and n > 1:
        urval = kvar
        s, fel2, logg = en(mode+'-ensam', 1)
        fel += [mode+'-ensam: '+x for x in fel2]
        loggar.append(logg)
        # Dör processen får de som inte hunnit köras inget svar. Det säger inget om dem, så de listas ihop.
        tysta = [x for x in kvar if status[x] == 'SAKNAS' and s['status'].get(x) == 'ok']
        if tysta:
            fel.append(f'{len(tysta)} prov fick inget svar med {n} trådar men är gröna ensamma, bland andra {tysta[:3]}')
        for x in kvar:
            if x in tysta:
                status[x] = 'ok-ensam'
                avsnitt[x] = s['avsnitt'].get(x, '')
            elif s['status'].get(x) == 'ok':
                samtidiga.append((x, status[x], orsak[x]))
                status[x] = 'ok-ensam'
                avsnitt[x] = s['avsnitt'].get(x, '')
                print('M2_SAMTIDIGT', k, x, 'blev', samtidiga[-1][1], 'med', n, 'trådar men är grönt ensamt', orsak[x].replace('\n', ' ⏎ ')[:600], sep='\t', flush=True)
            else:
                status[x] = s['status'].get(x, 'SAKNAS')
                orsak[x] = s['orsak'].get(x, 'inget svar i loggen')
    return dict(status=status, orsak=orsak, avsnitt=avsnitt, fel=fel, samtidiga=samtidiga, loggar=loggar)


if __name__ == '__main__':
    print(*tradar()[:1])
