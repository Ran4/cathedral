# integr: bygge, prov, bilder och mätning

Skripten som körde byggena 28 till 54 på användarens dator. De är skrivna för den datorn (tjänsten `cathedral-alibi-build`,
`bwrap`, ett riktigt grafikkort) och går inte att köra rakt av någon annanstans. Läs dem som beskrivning av stegen.

| Mapp | Innehåll |
|---|---|
| `mallar/` | `helprov_*`: svit i låst kopia av ett träd. `release_jobb.sh.mall`: release från noll. `spel_jobb.sh.mall` + `spel.sh`: bilder, export, headless och mätning. `spelvakt.sh`: avslutar jobbet om användaren börjar spela. `matare.py`, `processer.py`: minne och andra program |
| `vakter/` | stoppar jobb när användaren spelar eller bygger (`dagvakt.sh`), väntar in ett jobb (`vanta.sh`), återkallar ur kön (`aterkalla.py`) |
| `avlasning/` | `failures.py` och `panik.py`: röda prov ur en logg. `m53.py`, `m51c.py`, `storare.py`, `perf_start.py`: mätningar. `expjamfor.py`: två exporter av hinder |
| `indata/53`, `54`, `55` | planerna, körningarnas rader, kamerorna och packfilernas summor |
| `repl_funktioner.js` | hur jobben sattes ihop: sammanslagning utan arbetskopia, låsning, bygge |

En rad i `*-rader.tsv` är `spel NAMN STAD GRÄNS KONTOR DAG MILJÖ DRIVE`, där `DRIVE` är ett manus för `CATHEDRAL_DRIVE`
(`.claude/rules/CATHEDRAL_DRIVE.md`), eller `headless NAMN STAD ARGUMENT` för `cathedral-headless`.

I `indata/55` ligger också bilds rangordning av ringen innanför muren (1160), ägarnas planer (1172, 1177) och de 52 kamerorna.
**Natprovet (`headless`) kräver inget grafikkort** och går att köra var som helst. Bilderna, röktestet och mätningen kräver användarens dator.
