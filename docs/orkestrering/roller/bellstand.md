# bellstand · överlämning 2026-12-30

Rollen har även hetat coswald, skinners och taken. **Kvar att göra: bygge 55, "Vid murens fot", norr och öster.** Resten är levererat och ligger i `develop`.

## 1. Det jag äger i repot

| Vad | Filer |
|---|---|
| **Murens fot (55, pågår)** | `scripts/tally/wallfoot.py` (delarna, delas med wickmarket), `scripts/tally/wallfoot_north.py` (mina 13 sträckor), `NORTH_WALL` i `scripts/tally/streets.py`, `scripts/tally/ground/wall_*.json`, raderna `wall_*` i `YARDS` i `src/city/fronts.rs`, proven om `WALL` i `src/city/fronts/tests.rs`, `# bellstand` i `scripts/gator/plots.tsv`, verktygen i `scripts/murfot/` |
| Taken på vanliga hus | `scripts/roofs/`, `src/city/roofs.rs`, `assets/places/roofs.tsv` |
| Coswalds gård | `scripts/coswald/`, `src/city/coswald.rs`, `assets/places/coswald.bin`, `assets/textures/coswald_*` (målas av `paint.py`) |
| Klocktornet Bellstand | `scripts/bellstand/`, `src/city/bell_square.rs`, `scold.rs`, `bellfoot_*.rs`, `assets/places/bellstand.bin` |
| Skinners' Court | `scripts/skinners/`, `src/city/skinners.rs`, `assets/places/skinners.bin` |

## 2. Läget

**2026-12-30 kväll: alla 13 sträckor är packade slutligt, incheckade och lämnade till tråden som slår ihop 55.** Gren `claude/project-thread-1t0quh`, `.bin` och `.tsv` i `b8066883`. Den gamla grenen `vertical/t10-murfot-55` är inslagen och används inte mer.

- **Godkänt:** formen i bild för alla 13, nära och på håll, av granskaren 2026-12-30, och det gäller som klartecken från orkestratorn (17:19 UTC). Packa inte om dem. Användaren har fått bilder av alla 13 och har inte svarat.
- **Räknat i Python, båda städerna, 0 fel:** hinder, hinder mot alla i rollistan (minst 0,61 m), gångvägar, grindar, mål, regntak. 3 816–14 856 trianglar nära och högst 994 på håll (tak 15 000 och 1 000).
- **Sett i Blender ur de packade formerna:** alla 13 av granskaren, nära och på håll.
- **Titta på i spelets bilder:** de gröna och blå dörrarna i stängslet på lott 2 (`wall_leases`) är bruna på håll.
- **Inte gjort av den här rollen:** kompilerat, provkört, mätt, sett i spelet.

## 3. Kvar, i ordning

1. ~~Slå in 54, visa formen, packa slutligt~~: gjort 2026-12-30. Numren nedan är de gamla, för andra hänvisar till dem.
4. **Kompilera och kör proven** `what_stands_by_the_wall_leaves_the_houses_as_they_are`, `one_goes_in_at_the_gates_by_the_wall` och `what_stands_on_the_street_stops_a_body`, sedan hela sviten. Kan falla: ett antal i `PLACES`, och `the_stone_ends_at_open_ground` tills steg 5 är gjort.
5. **Gångnätet och marken, efter att hindren är med:** hindren är raderna `thing` i `assets/places/wall_*.tsv`. Exportera kollisionen, baka om näten i båda städerna (stegen står i rollen folks överlämning), kör sedan `uv run --script scripts/gator/mask.py` (en gång för alla ytor), sedan proven igen.
   - **Lägg en väg in i två gårdar,** annars når två personer inte närmaste gatunod inom 30 m: `p0091` genom öppningen vid (145,5; −448,5) och `p008e` genom den vid (76,4; −449,9). Rollen folk lovade göra det i bakningen av 55.
   - **Elva i rollistan börjar dagen här:** `p009d p007q p00ay p00ax p00aw p0091 p008e p003y p004w p001u p004d`. Alla står fritt nu. Flytta saker, aldrig dem. `scripts/murfot/personer.py` räknar avståndet.
6. **Bilder i spelet:** 61 kameror i `scripts/murfot/indata/kameror-55-murfot.tsv`. `kv-*` är granskarens egna från före-bilderna, `mf-*` är mina. Fyra tas 20:20, bilder tas bara 07:00–21:00.
7. **Mät farten:** högst 0,2 ms per plats. Spak: `CATHEDRAL_NO_FRONTS=wall_moulds,wall_kiln,…`, med och utan i samma körning, aldrig mot en annan körning. Kräver grafikkort.
8. **Senare:** sidan OM (sydöst, `kv-OM-02`) väntade på bilden av 54, för den ser in över tallys kyrkogård.

**Taken, öppen fråga:** i mätningen av 52 låg de på två platser (TK05, TK07) över gränsen 0,3 ms, godkänt som undantag. **De ger inte fler ting:** 43 653 både med och utan, så att slå ihop delar hjälper inte. Mät först med åtta varv och `CATHEDRAL_PERF=systems`, med och utan `CATHEDRAL_PLAIN_ROOFS=1`, och ändra sedan.

## Regler för platserna (uppdraget till 55)

- Mellan mur och hus är det 30–34 m. Det som står mot muren tar 10–20 m, så att gatan blir en gata. Lämna 3,2 m där vagnar går och 1,6 m annars. Högst 60 m tomt i sträck (nu 27).
- Inga nya personer, inga högre hus, inga nya materialsorter, båda städerna, enkel form på håll från början. Det gömda ryktet om rosstrålen bekräftas aldrig.
- Användaren: "INTE fler kvistar. Det jag vill ha mer av är stora former och färg."

## 4. Så gör man om det

**`scripts/murfot/README.md` har alla kommandon.** Inget i skripten pekar utanför repot. Behövs: Blender 5.3.1, `uv`, Python med numpy, scipy, pillow och shapely, `zstd` för texturer och Git LFS. Ritningen använder processorn, inget grafikkort. Alla kontroller är körda från `scripts/murfot/` 2026-12-30, på alla 13 sträckor, med 0 fel. `rita.sh` är körd i molnet med Blender 5.3.1 samma dag: utkast, slutlig packning, fötter och bilder. `kolla.sh` kör alla kontroller på drygt två minuter.

**Ändra en plats:** koden i `wallfoot_north.py`, titta med `titt.py`, räkna med `fronts.py NAMN`, kör kontrollerna, packa och rita. Flyttas en sträcka eller byter den hus: kör `uv run scripts/tally/ground.py NAMN` först, och ändra `PLACES`. Mått: `u` är meter längs murens sida från hörnet, `d` meter ut från murens insida.

## 5. Fällor

1. **Spelets jord ligger 3,5 cm under gatan,** och Blender visar jord där spelet lägger gatsten, upp till 9 m från en gata. Skriv in ytan i `plots.tsv`.
2. **Allt fast mellan 0,22 och 2,58 m måste ha ett hinder** (`foot.stops`). Bara löv (`plaster`) och tvätt (`cloth`) slipper.
3. **Ett hus kan bara bära en sträcka,** och allt måste ligga inom 45 m från sträckans mitt.
4. **Smala ytor tätt ihop får svarta ändar** av skuggräkningen. Ge `probes` en bit ut från ytan.
5. **Bilden på duken täcker två meter:** med uv i meter ser lakan ut som puts.
6. **Den enkla formen tar över på 95 m.** Rita båda från samma kamera, annars hoppar taket eller trappan. `titt.py … far`.
7. **Det som ser rätt ut i `titt.py` kan vara fel i Blender,** för den saknar bilderna. Ris såg ut som stockar och strävpelare som hål.
8. **Kontrollera formen, inte bara talen:** en hög fem centimeter in i muren gav 16 hörn utan hinder.
9. **Grindar ska stå öppna 88–95°,** annars kommer spelaren inte in. Suggans är stängd med flit.
10. **wickmarket använder samma `wallfoot.py`.** Ändrar du en del där ändras deras bilder och trianglar. Deras gren: `vertical/t10-murfot-soder-55`. Har den `climb` kvar ska den bort: trappan har stegen på håll själv nu.
11. **`hinder.py` ser inte rollistan,** bara gator, dörrar och de vanliga invånarnas platser. Kör `personer.py` också: den fann fem som stod i eller för nära något.
12. **Den enkla formen blir lätt för ljus:** spåntak, brädsidor och ris behövde ungefär halva tonen. Trappan var i stället för mörk. Rita samma bild med `FAR=yes` och `FAR=no` och jämför.
13. **`wall_bakers` har 14 804 trianglar och `wall_moulds` 994 på håll.** Lägg inget mer där.
