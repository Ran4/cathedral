# Mätningen natten till 2026-12-31

Gjorda 2026-12-30 08:06 med mallen som väntar in lugn dator (under 2 kärnor hos andra) och skriver `processer.tsv`. **Inget är skickat. Skickas bara på orkestratorns ord, tidigast 01:00.**

| Jobb | Rader | Ungefär |
|---|---:|---:|
| `measure-n53b-1-platser` | 16 | 55 min |
| `measure-n53b-2-arenden` | 8 | 80 min |
| `measure-n53b-3-start` | 12 | 12 min |
| `measure-n53b-4-taken` (på 52e-release) | 20 | 30 min |

Tillsammans omkring tre timmar, plus väntan på lugn. Kvar till 54: omkring 1 h 45 min före 05:45.
Skicka: `skicka(jobb, nOwn[jobb])`. Läs av: `/home/ran/tmp/cathedralbevy/claude-1000/s/962308477669/scratchpad/nu27/m53.py`, `storare.py`, `perf_start.py`, `perf_stages.py`.
Program: `53e-release` mot `56r-6-release` (develop med rösterna). Ändras `spel_jobb.sh.mall` måste de göras om under nya namn.

Gjorda om 2026-12-30 08:15 som `measure-n53b-*` med den rättade spelvakten. **`measure-n53-*` ska inte skickas,** de har den gamla vakten.
