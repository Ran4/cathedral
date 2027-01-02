# Vid murens fot (bygge 55): kontroller och ritning

Verktygen till ringgatan innanför stadsmuren, norr och öster. Formen själv ligger i `scripts/tally/wallfoot.py` (delarna) och
`scripts/tally/wallfoot_north.py` (platserna). Planen: `features/implemented/vertikalitet/M15_vid_murens_fot.md`. Allt körs från repots rot.

## Förbered (en gång)

```sh
P() { uv run --no-project --with numpy --with scipy --with pillow --with shapely python "$@"; }
P scripts/murfot/marknat.py                                      # markens höjder till Blender, 4 s, till scripts/murfot/ut
P scripts/coswald/paint.py --png scripts/murfot/ut/tex           # bilderna på ek, sten och tegel som Blender behöver
P scripts/tally/paint.py --png scripts/murfot/ut/tex             # säckväven
```

Blender 5.3.1 (i molnet: `bash /mnt/project-files/blender/installera.sh`, sätt sedan `BLENDER=` till programmet). Bilderna kräver
`assets/places/market.bin` och `assets/textures/ombreval_*.png` ur Git LFS, omkring 25 MB:
`git lfs pull --include="assets/places/market.bin,assets/textures/ombreval_*.png"`. Stadsmuren kommer med i bilden ur `scripts/wall`.

## Se

* `LANE=19 P scripts/murfot/titt.py wall_moulds 3 ut.png 69.5,24.5,1.6,88,14,2,60 [far]`: en snabb bild utan Blender på en sekund. Talen är
  u,d,höjd för kameran, u,d,höjd för det den ser på, och bildvinkeln. `3` är kanten (`indata/kant.txt`), `LANE` gatans mitt i meter från muren, `far` den enkla formen.
* `scripts/murfot/rita.sh lista wall_moulds`: packar ett utkast och ritar vyerna i `indata/vyer.json` i Blender, omkring en minut per sträcka.
* `scripts/murfot/rita.sh hel wall_moulds=`: bara bilderna, i 1120 × 630, av det som är packat. `CITY=level` före ger den platta staden.
  Med `TRADAR=1` kan fyra sträckor ritas samtidigt på fyra kärnor.
* `indata/lage-2026-12-30.jpg`: så här såg det ut när arbetet lämnades över.

## Packa skarpt

`scripts/murfot/rita.sh packa NAMN …`, 15 till 30 sekunder per sträcka, och sedan **alltid** `scripts/murfot/rita.sh fotter NAMN …`: det räcker
det som står på marken ner till den, för jorden ligger lite under gatan. En andra körning av `fotter` ska hitta 0 delar.

## Kontrollera (alla ska ge 0 fel)

`scripts/murfot/kolla.sh` kör allt i tabellen utom den sista raden, fyra i taget, på omkring två minuter och skriver en rad om varje. `ingang.py` ska säga `nadd` för varje mål.

| Skript | Vad |
|---|---|
| `P scripts/tally/fronts.py wall_moulds` | trianglar nära och på håll. Raden `WRONG` får inte komma |
| `stoppar.py [sträcka …]` | hörn mellan 0,22 och 2,58 m som inget hinder täcker |
| `hinder.py` | hinder för nära gångnätet, en dörr eller en plats där någon står |
| `personer.py` | att alla i rollistan börjar dagen minst 0,61 m från varje hinder. `hinder.py` ser dem inte. Flytta saken, aldrig personen |
| `gang.py` | provet om gångvägar i båda städerna |
| `tak.py` | taken som stoppar regnet |
| `krock.py` | det som möter murens strävpelare. Tak och högar får göra det |
| `svavar.py` | delar som inget bär. Virkesstaplarna och riset ger falska träffar |
| `ingang.py [scripts/murfot/indata/mal2.json]` | att spelaren kommer in genom grindarna |
| `scripts/murfot_soder/farg.py NAMN …` | färger över 4, som inte går i filen. Ska vara tyst |
| `prova_vagar.py` | vägarna i Rust-provet `one_goes_in_at_the_gates_by_the_wall` |
| `uv run --script scripts/gator/mask.py --plots` | ytorna i `scripts/gator/plots.tsv` |
