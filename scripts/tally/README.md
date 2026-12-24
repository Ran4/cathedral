# Tally Bridge och Tallage

Formen till bron, tullens torn, magasinets lofter, vågen med sin bod, varorna och oket. Specen är
`features/vertikalitet/M7A_tallage_tally_cut.md`.

| Fil | Vad |
|---|---|
| `kit.py` | Verktygen: balkar, stenar, rep, hjul, murar och valv. Bygger på `scripts/coswald/kit.py` |
| `frame.py` | Korsvirke, fönster, svalgångar, tak och skorstenar |
| `bridge.py` | Bron, pelaren, tornet och lofterna |
| `square.py` | Vågen, vågboden, varorna och oket. Oxarna själva är `src/smart_actors/oxen.rs` |
| `form.py` | Sätter ihop allt och skriver ut hur många trianglar varje material har |
| `pack.py` | Lägger skugga i hörnens färg och skriver `assets/places/tally.bin` |
| `paint.py` | Målar balarnas väv |
| `cut.py` | Fronterna längs resten av The Cut (`M7A_the_cut.md`), med marken i `cut_ground.json`. Packas med `pack.py -- --cut` |
| `market.py` | Frukten, ostarna och vaxet på stadens gemensamma stånd (`src/city/market_stalls.rs`). Packas med `pack.py -- --market` till `assets/places/market.bin` |
| `look.py` | Ritar platsen i Blender med spelets ljus, utan att bygga spelet |

```sh
blender --background --threads 2 --python scripts/tally/pack.py               # --draft går fortare, för en första titt
blender --background --threads 2 --python scripts/tally/look.py -- UTMAPP lore tallage --sun evening --tex TEXTURMAPP
```

`TEXTURMAPP` har PNG-kopior av `coswald_stone`, `coswald_oak`, `coswald_tile` och `tally_sacking` med reliefer. Den sista
skrivs av `paint.py --png TEXTURMAPP`, och utan `--png` blir det `.ktx2` till spelet. Checka in `tally.bin` och `.ktx2`
först när de levereras.

**Rita alltid i båda städerna,** med `--city terraces --ground HÖJDER.npz` först. Den klättrande är spelets förval, och där
ligger husen olika högt: det som följer ett hus kan inte ställas på torgets höjd.

Flyttas vågens arm ska `PIVOT` ändras på tre ställen: `square.py`, `look.py` och `src/city/tally.rs`. Där står också
skorstenarnas mynningar, lyktorna och takens höjder, och proven i `src/city/tally/tests.rs` håller dem mot formen.
