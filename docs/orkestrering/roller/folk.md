# folk · överlämning · 2026-12-30

Jag äger gångnätet i båda städerna, hur invånarna går, vagnarnas spår, reglerna för var folk står och simuleringens fart per bildruta. **Till 55 återstår en sak: baka om näten när bellstands och wickmarkets kod är inne.** Resten är klart.

Två städer delar samma plan: den platta (`City::Level`) och den som klättrar (`City::Terraces`, standard). Allt måste hålla i båda.

## 1. Vad jag äger

| Var | Vad |
|---|---|
| `assets/world/navigation.json`, `.bin` och samma i `assets/world/terraces/` | gångnätet: noder, länkar, dörrar, platser där folk står, och öppen mark i rutor om 25 cm. **Ändras bara av skripten nedan** |
| `assets/world/door_props.json`, `collision_footprints.json` | skrivs av ett prov i spelet (`export_collision_footprints`), läses av bakningen |
| `scripts/shut_streets.py` | **bakningen som gäller nu:** lägger bara om länkar som något nytt stänger |
| `scripts/bake_navigation.py`, `scripts/terrain/bake_terrace_navigation.py` | hela bakningen, från början. Behövs bara om en dörr måste flytta eller ny mark ska användas |
| `scripts/nav_links.py`, `door_props.py`, `bake_resident_places.py`, `bake_resident_groups.py`, `bake_route_clearance.py` | delar som de använder |
| `scripts/bake_places.py`, `bake_homes.py`, `nav_numbers.py` | platser, hem och kontroll av nodnummer |
| `scripts/folk/baka.sh`, `scripts/folk/indata/` | bakning och alla mina kontroller i ett kommando |
| `crates/cathedral-sim/src/nav/` | läser nätet, söker vägar |
| `crates/cathedral-sim/src/round/`: `residents.rs`, `residents/visits.rs`, `residents/turns.rs`, `outings.rs` | extra invånare, deras ärenden och byten, rollistans ärenden mellan klockorna |
| samma mapp: `cart_road.rs`, `wagon.rs`, `standing.rs`, `stand_table.rs`, `bread_line.rs`, `waiting.rs`, `at_work.rs` | vagnarnas spår, var var och en står, köerna, arbetsplatser |
| `src/city/door_props.rs` | tunnor, lådor, säckar och ved vid dörrarna, och brädorna i fyra trånga gränder |

Beskrivet i `features/runt_sakerna_vid_dorrarna.md`, `arenden_mellan_klockorna.md`, `gangvagarna_bakas_om.md`, `ingen_star_i_nagon.md` och "After a change" i `scripts/terrain/README.md`.

## 2. Läget

- **`vertical/t3c-54-nat`, `SHA fylls i så snart kontrollerna är klara`:** de nya näten för 54, ovanpå `vertical/t0-bygge-54` `59a8464`. **Integr slår in den i 54 efter sviten.** Där ligger också `scripts/folk/`.
- All annan kod från mig är redan inne i 54 (`f33d8fa` och `609cff7`). Grenarna `vertical/t3c-54-prov*` är bara prov och ska aldrig slås in.

**Näten är bakade två gånger, kontrollerna körs just nu.**

## 3. Vad som är kvar, i ordning

1. **54 (görs här, inte i molnet):** integr kör sviten på näten, exporterar hindren en sista gång i kväll och jämför summorna. Är de lika behövs ingen ny bakning. Gator eller integr kör sedan `scripts/gator/mask.py`.
2. **54, att titta på:** bild har inte sett brädorna i de fyra gränderna än, vid `omb_f0276` (171; −72), `omb_f0296` (245; −321), `omb_f0054` (−195; −331) och `omb_f0015` (−231; −125). Integr tar om de bilderna.
3. **55, bakningen.** Bellstand (norr och öster) och wickmarket (söder och väster) bygger skjul, täppor och stängsel längs stadsmurens insida. Kod klar var satt till 2026-12-31 18:00, bakning samma kväll. Först när **båda** är inne i samma gren: kör exporten, sedan avsnitt 4. **Godkänt av orkestratorn:** metoden att bara lägga om det som stängs.
   - **Två i rollistan börjar innanför ett stängsel** på bellstands gårdar. Räknat rakt mellan hörnen har `p0091` 27,7 m ut (klockgjutarna, (155,8; −467,2) ut genom (145,5; −448,5)) och `p008e` 27,3 m (gaturensarna, (78,8; −467,0) ut genom (76,4; −449,9)). **Gränsen är 30 m**, annars kommer de aldrig ut. Kontrollen `ut.py` säger till. Blir det för långt måste gårdens öppning flyttas närmare, eller så läggs en nod innanför den.
   - **Bertran Hobbe (`e7mil`)** börjar i det tomma facket i stallet vid (−348,25; −12,25). På wickmarkets första lista var marken stängd där. Enligt den nya har hen minst 0,5 m fritt. Inte kontrollerat av mig.
   - **Grisarnas väg** till Renn Crakes dörr (`omb_i0520`) går nära wickmarkets plats 7. Kontrollen `gris_prov.py` går hela vägen.
4. **Önskat av wickmarket, inte beställt:** ett par ärenden till packsadlarna innanför Wool Gate (södra muren, x 12 till 30), dit ingen går i dag. Det är en rad i `STREETS` i `residents/visits.rs`.
5. **Fartmätning av ärendena:** högst 0,3 ms per bildruta, annars tas de bort. Spaken `CATHEDRAL_NO_VISITS=1` stänger dem. 53 mäts natten till 2026-12-31 och 54 natten till 2027-01-01, här på datorn med grafikkort.

## 4. Så gör man om bakningen i molnet

Ingen Blender, inget grafikkort. `uv` hämtar paketen (numba 0.68.1, numpy 2.5.5, pillow 13.0.0, scipy 1.18.1). Under 2 GB minne och en tråd, omkring fem minuter med kontrollerna. **Inget läses utanför repot.**

```sh
cargo test export_collision_footprints -- --ignored --nocapture   # skriver hinderlistan och sakerna vid dörrarna
bash scripts/folk/baka.sh SHA_FÖR_FÖRRA_BYGGET                    # de nät som man utgår från, aldrig ett provs
uv run --script scripts/gator/mask.py && uv run --script scripts/gator/mask.py --check
cargo test --workspace && cargo test --workspace -- --ignored slow::
```

**Så här ska utskriften se ut:** `same` · `0 taken out` · `lost: 0` · `houses that have lost their people: none` · `kolla.py`: 0 saker som en väg rör vid, och ingen rad som börjar med `hjul` · `omvagar.py`: inget par mer än 30 m längre · `gris_prov.py`: 9 av 9 hemma, 0 fel · `ut.py`: ingen stängd. **Dunstan Pike (`amt4p`) skrivs alltid ut utan väg,** för hen står i kyrkan och avskriften kan inte kyrkans gångar.

**Tal i proven som ändras vid varje bakning.** `tal.py` och `avtryck.py` räknar fram dem:
- avtrycken i `crates/cathedral-sim/src/nav/navigation_tests.rs` (två) och `src/smart_actors/local_engine.rs` (`checkpoint.geometry`)
- antalet egna platser i `src/smart_actors/home_doors/tests.rs` (sök `count, distant`)
- `ROOMS` i `crates/cathedral-sim/src/street_surface/tests/city.rs`, och 988 och 931 i `src/city/home_doors/tests.rs`, om de har ändrats

**Efter en bakning går äldre sparningar inte att ladda.** Orkestratorn har godkänt det för 54. Fråga för 55.

## 5. Fällor

1. **Utgå alltid från förra byggets fyra nätfiler,** både `.json` och `.bin`. Bakningen läser filen den skriver över, så ett misslyckat försök smittar nästa.
2. **Kör inte hela bakningen för att något nytt har ställts ut.** Den bygger nätet från början, och då fick en tunna vid en dörr grannen att gå en annan gata: 13 prov röda.
3. **Faller ett av provens tal på något annat än `tal.py` säger** är det räkningen som är fel. Skriv aldrig bara in det nya talet.
4. **Läs raden `hjul` i `kolla.py`.** En sak 38 cm från vagnens spår fällde provet, och raden stod där.
5. **Bakningen vet inte allt som står i staden,** till exempel gödselhögarna och godset på Alder Moorings. Sex saker är undantagna för hand i `NOT_THERE` i `scripts/door_props.py`.
6. **Petronel har två lika långa vägar till brunnen,** 5 cm isär. En liten ändring på den ena får två grisar att springa in i varandra.
7. **Kör aldrig `bake_homes.py` utan `--doors`,** och aldrig `cargo test -- --ignored` utan `slow::` eller provets eget namn.
8. **Vägen från en startplats till gatan får vara högst 30 m** (`street_connector`), och den går aldrig genom ett hinder.
9. **Positionsspår visar folk ute på natten som spelet gömmer inomhus.** Kontrollera mot en bild innan du kallar det ett fel.
10. **De extra invånarna är 0 som standard, men användaren spelar med 1 000** (`CATHEDRAL_EXTRA_NPCS=1000`). Prova båda.

## 6. De som börjar dagen nära nya hinder

Startplatsen står i `lore/characters/*/ID_*.json`, `spawn_location`. Den får inte hamna på stängd mark: 35 cm fritt åt alla håll. `ut.py` prövar alla 519 i båda städerna. **Stämmer det inte ska den som äger hindret flytta det, inte personen.**

| Vid | Person och startplats (x; z) |
|---|---|
| Bellstands del av muren, 55 | `p0091` Clemence Quern (155,8; −467,2) och `p008e` Warin Tarn (78,8; −467,0), **innanför stängsel, se avsnitt 3** · `p004d` Renn Rusk (−173,2; −460,2), 60 cm fritt vid tvätten · `p009d` Grigor Sedge (342,4; 182,8) · `p007q` Jos Ashe (344,8; 43,8) · `p00ay` Colm Dunn (337,6; −166,1) · `p00ax` Pin Wren (335,9; −193,5) · `p00aw` Osanne Wren (330,8; −292,2) · `p003y` Segwin Sark (−54,2; −460,2) · `p004w` Ewart Mott (−26,2; −460,2) · `p001u` Tobin Toll (−82,2; −453,2) |
| Wickmarkets del av muren, 55 | `e7mil` Bertran Hobbe (−348,2; −12,2), i stallets tomma fack · `p006x` Gile Wren (323,8; 295,8), minst plats av alla, 0,50 m · `p007o` Warin Wren (330,8; 211,8), i den sjätte täppan · `c3wnk` Dunstan Crake (−278,6; 336,8) · `fc2hb` Cobb Hobbe (−340,5; 155,8) · `g5brt` Bertran of the Ox (−347,2; −137,7) · `p0046` Renna Kern (197,4; 336,8) |
| Kyrkans gård, inne i 54 | `p009u` Grigor Pike (218,8; −243,2): 26,5 m ut genom grinden i den platta staden. Flytta inte grinden längre bort |

**De slutliga hinderlistorna till 55 fanns inte när det här skrevs.** Ägarnas egna räkningar säger att alla utom de två innanför stängsel går fritt ut.
