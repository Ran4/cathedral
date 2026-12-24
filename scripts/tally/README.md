# Tally Bridge och Tallage

Formen till bron, tullens torn, magasinets lofter, vågen med sin bod, varorna och oxarna. Specen är
`features/vertikalitet/M7A_tallage_tally_cut.md`.

| Fil | Vad |
|---|---|
| `kit.py` | Verktygen: balkar, stenar, rep, hjul, murar och valv. Bygger på `scripts/coswald/kit.py` |
| `frame.py` | Korsvirke, fönster, svalgångar, tak och skorstenar |
| `bridge.py` | Bron, pelaren, tornet och lofterna |
| `square.py` | Vågen, vågboden, varorna och oxarna |
| `form.py` | Sätter ihop allt och skriver ut hur många trianglar varje material har |
| `pack.py` | Lägger skugga i hörnens färg och skriver `assets/places/tally.bin` |
| `look.py` | Ritar platsen i Blender med spelets ljus, utan att bygga spelet |

```sh
blender --background --threads 2 --python scripts/tally/pack.py               # --draft går fortare, för en första titt
blender --background --threads 2 --python scripts/tally/look.py -- UTMAPP lore tallage --sun evening --tex TEXTURMAPP
```

`TEXTURMAPP` har PNG-kopior av `coswald_stone`, `coswald_oak` och `coswald_tile` med reliefer. Checka in
`tally.bin` först när den levereras.

Flyttas vågens arm ska `PIVOT` ändras på tre ställen: `square.py`, `look.py` och `src/city/tally.rs`. Där står också
skorstenarnas mynningar, lyktorna och takens höjder, och proven i `src/city/tally/tests.rs` håller dem mot formen.
