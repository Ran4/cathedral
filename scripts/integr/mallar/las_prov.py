"""Läser utskriften från libtest, även från cargo test med flera program i samma logg.

Ett provs egna utskrifter kan hamna mellan namnet och "ok" (12b, 2026-12-22). Därför läses hela
avsnittet efter namnet, och summan måste gå ihop med både "running N tests" och "test result".
Går den inte ihop är loggen inte godkänd, vad de enskilda proven än säger.

Med --show-output står varje provs utskrift i ett eget avsnitt under "successes:" eller "failures:".
Då går den att läsa även när proven körs i flera trådar.
"""
import re, sys
from collections import Counter
from pathlib import Path

ANSI = re.compile(r'\x1b\[[0-9;]*m')
START = re.compile(r'(?m)^running (\d+) tests?$')
NAMN = re.compile(r'(?m)^test (\S.*?)(?: - should panic)? \.\.\. ')
SLUT = re.compile(r'(?m)^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out')
PROGRAM = re.compile(r'(?m)^\s+(?:Running|Doc-tests) (.+)$')


def utfall(avsnitt):
    rader = [r.strip() for r in avsnitt.splitlines()]
    for ord_ in ('FAILED', 'ok'):
        if ord_ in rader:
            return ord_
    if any(r == 'ignored' or r.startswith('ignored, ') for r in rader[:1]):
        return 'ignored'
    # En annan tråd skrev mellan "ok" och dess radbrytning (27b, 2026-12-23): "ok[night] …" och sedan en tom rad.
    # Summorna, och med --show-output listan över lyckade, avgör om det stämmer.
    for ord_ in ('FAILED', 'ok'):
        # Ibland hinner den andra tråden några rader till innan radbrytningen kommer (s47d, 2026-12-26).
        if any(r.startswith(ord_+'[') and not all(rader[i+1:i+6]) for i, r in enumerate(rader)):
            return ord_
    # Provets sista egna rad saknade radbrytning. Summorna nedan avgör om det stämmer.
    for ord_ in ('FAILED', 'ok'):
        if any(r.endswith(ord_) for r in rader):
            return ord_
    return 'OKLAR'


def las(text):
    """Ett svar per provprogram: program, status per prov, orsaker, summor och fel i själva loggen."""
    text = ANSI.sub('', text)
    starter = list(START.finditer(text))
    svar = []
    for i, start in enumerate(starter):
        hela = text[start.end():starter[i+1].start() if i+1 < len(starter) else len(text)]
        fore = PROGRAM.findall(text[starter[i-1].end() if i else 0:start.start()])
        fel = []
        slut = SLUT.search(hela)
        kropp = hela[:slut.start()] if slut else hela
        # Listan över fel sist i loggen, där varje namn står på en egen indragen rad.
        delar = re.split(r'(?m)^failures:$', kropp)
        prov, detaljer = delar[0], delar[1:]
        prov, *lyckade = re.split(r'(?m)^successes:$', prov)
        avsnitt = {}
        for del_ in lyckade[:1]+detaljer[:1]:
            for m in re.finditer(r'(?ms)^---- (\S+) stdout ----\n(.*?)(?=^---- \S+ stdout ----$|\Z)', del_):
                avsnitt[m[1]] = m[2]
        poster = list(NAMN.finditer(prov))
        status, egna = {}, {}
        for j, m in enumerate(poster):
            if m[1] in status:
                fel.append('provet finns två gånger: '+m[1])
            egna[m[1]] = prov[m.end():poster[j+1].start() if j+1 < len(poster) else len(prov)]
            status[m[1]] = utfall(egna[m[1]])
        antal = Counter(status.values())
        if len(poster) != int(start[1]):
            fel.append(f'running säger {start[1]}, loggen har {len(poster)}')
        if antal['OKLAR']:
            fel.append('oklara: '+', '.join(sorted(n for n, s in status.items() if s == 'OKLAR')[:20]))
        if not slut:
            fel.append('test result saknas')
        else:
            sagt = dict(ok=int(slut[2]), FAILED=int(slut[3]), ignored=int(slut[4]))
            last = {k: antal[k] for k in sagt}
            if sagt != last:
                fel.append(f'test result säger {sagt}, loggen ger {last}')
            if int(slut[5]):
                fel.append('measured är inte noll')
            if (slut[1] == 'ok') != (int(slut[3]) == 0):
                fel.append('test result motsäger sig självt')
        roda = {n for n, s in status.items() if s == 'FAILED'}
        listade = set(re.findall(r'(?m)^    (\S.*)$', detaljer[-1])) if detaljer else set()
        if roda != listade:
            fel.append(f'listan failures skiljer: {sorted(roda ^ listade)[:20]}')
        if len(lyckade) > 1:
            grona = {n for n, s in status.items() if s == 'ok'}
            namngivna = set(re.findall(r'(?m)^    (\S.*)$', lyckade[1]))
            if grona != namngivna:
                fel.append(f'listan successes skiljer: {sorted(grona ^ namngivna)[:20]}')
        orsak = {}
        for n in roda:
            m = re.search(r'(?ms)^---- '+re.escape(n)+r' stdout ----\n(.*?)(?=^---- |\Z)', detaljer[0]) if detaljer else None
            # Med --nocapture finns inget eget avsnitt. Då står orsaken direkt efter namnet.
            text_ = m[1] if m else egna[n][max(0, egna[n].find('panicked at')):]
            # Provets egna utskrifter kan vara långa. Orsaken börjar på raden där det föll.
            fall = text_.find('panicked at')
            if fall > 0:
                text_ = text_[text_.rfind('\n', 0, fall)+1:]
            orsak[n] = text_.split('stack backtrace:')[0].strip()[:900]
        svar.append(dict(program=fore[-1] if fore else '-', status=status, orsak=orsak, fel=fel, avsnitt=avsnitt,
                         filtrerade=int(slut[6]) if slut else None))
    return svar


if __name__ == '__main__':
    daligt = 0
    for fil in sys.argv[1:]:
        svar = las(Path(fil).read_text(errors='replace'))
        if not svar:
            print(fil, 'inget provprogram i loggen')
            daligt += 1
        for s in svar:
            print(fil, s['program'], dict(Counter(s['status'].values())), 'fel i loggen:', s['fel'] or 'inga')
            for n, o in s['orsak'].items():
                print('  FAILED', n, '|', o.replace('\n', ' ⏎ '))
            daligt += bool(s['fel'] or s['orsak'])
    raise SystemExit(1 if daligt else 0)
