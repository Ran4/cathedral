# folk · överlämning · 2026-12-30

Jag äger gångnätet i båda städerna, hur invånarna går, vagnarnas spår, reglerna för var folk står och simuleringens fart per bildruta. **Näten till 55 är bakade 2026-12-30 och ligger på `claude/project-thread-6ivpav`.** Kvar är spelets egna prov på dem, gatstenen, och bilder och mätning på datorn.

Folk, integr, bild, gator, bellstand, wickmarket, maren och tally är roller, alltså sessioner som äger var sin del. Två städer delar samma plan: den platta (`City::Level`) och den som klättrar (`City::Terraces`, förval). Allt måste hålla i båda.

## 1. Vad jag äger

| Var | Vad |
|---|---|
| `assets/world/navigation.json`, `.bin` och samma två i `assets/world/terraces/` | gångnätet: noder, länkar, dörrar, platser där folk står, och öppen mark i rutor om 25 cm. **Ändras bara av skripten nedan** |
| `assets/world/collision_footprints.json`, `door_props.json` | hindren, och sakerna vid dörrarna. Skrivs av provet `export_collision_footprints` |
| `scripts/shut_streets.py` | **bakningen som gäller:** lägger bara om länkar som något nytt stänger |
| `scripts/bake_navigation.py`, `scripts/terrain/bake_terrace_navigation.py` | hela bakningen, från början. Bara om en dörr måste flytta eller ny mark ska användas |
| `scripts/nav_links.py`, `door_props.py`, `bake_resident_places.py`, `bake_resident_groups.py`, `bake_route_clearance.py` | delar som de använder |
| `scripts/bake_places.py`, `bake_homes.py`, `nav_numbers.py` | platser, hem och kontroll av nodnummer |
| `scripts/folk/baka.sh`, `scripts/folk/indata/` | bakningen och alla kontroller i ett kommando |
| `crates/cathedral-sim/src/nav/` | läser nätet, söker vägar |
| `crates/cathedral-sim/src/round/`: `residents.rs`, `residents/visits.rs`, `residents/turns.rs`, `outings.rs` | extra invånare, deras ärenden och byten, rollistans ärenden mellan klockorna |
| samma mapp: `cart_road.rs`, `wagon.rs`, `standing.rs`, `stand_table.rs`, `bread_line.rs`, `waiting.rs`, `at_work.rs` | vagnarnas spår, var var och en står, köerna, arbetsplatser |
| `src/city/door_props.rs` | tunnor, lådor, säckar och ved vid dörrarna, och brädor i fyra trånga gränder |

Beskrivet i `features/implemented/runt_sakerna_vid_dorrarna.md`, `arenden_mellan_klockorna.md`, `gangvagarna_bakas_om.md`, `ingen_star_i_nagon.md` och "After a change" i `scripts/terrain/README.md`.

## 2. Läget

**Näten till 55, `52eee105` på `claude/project-thread-6ivpav`,** bakade från 54:s nät (`3e8892b`) med alla former vid muren och mitt emot den (`393f5f4a`). Två bakningar ger samma filer. Utskriften ligger i `scripts/folk/indata/facit-55.txt`.

| Räknat på 55:s nät | Platt | Klättrande |
|---|---:|---:|
| Länkar som är borta eller ligger på ett annat ställe | 0 | 0 |
| Länkar som har fått en annan bredd | 146 | 167 |
| Längsta nya omväg mellan två dörrar | 0 m | 0 m |
| Hus som har förlorat sitt folk | 0 | 0 |
| Platser där folk står (54) | 8 873 (8 868) | 7 143 (7 133) |

I den klättrande staden lade bakningen själv tre vägar in: till gårdarna vid (157; −467) och (101; −467), och till (341; −91). I den platta behövdes inga. **Sparningar från 54 går inte att ladda i 55.**

**Näten efter 55** är bakade 2026-12-31 från `5a2d6cd7`, i tråden om portarna, och går in tillsammans med dem. Ingen länk, nod eller dörr har flyttats. Två saker är ändrade:

- Ingen har en plats där bladen i Stone Gate och River Gate går, eller utanför dem (`scripts/gate_leaves.py`). Det tog 19 platser i varje stad: 8 854 och 7 124 är kvar.
- Ett hinder som är tunnare än en ruta och står snett släpper inte längre igenom någon (`between_the_rows` i `scripts/bake_navigation.py`). Tolv rutor stängdes i varje stad, vid stängslen kring (158–190; 304–325).

**Sparningar från 55 går inte att ladda i det bygget,** i någon av städerna.

**Näten till 58** är bakade 2026-12-31 från `c284e41d` (57). Bara den platta stadens `navigation.json` är ändrad:

- 91 länkar är lagda där två gator möttes utan en (`close_gaps` i `scripts/shut_streets.py`). Inget nummer och ingen plats är flyttad, och ingen har förlorat sin plats. Folk går i genomsnitt 680 m från dörr till dörr, mot 1 015. Länkarna får ingen gatsten: de står i `unpaved_ways`.
- Sju ställen är kvar med flit. Två vägar får inte bli kortare (`KEPT`): grisarnas från River Gate till Chain Well, och den genom The Needle till statyn. Med alla 95 länkarna blev bara en gris kvar i ledet och folk från Cinder Row gick runt The Needle. Två prov i spelet såg det (`pigs`, `needle`).
- Prov som räknade med omvägarna faller. Låt dem räkna ut vägen ur nätet i stället för att byta tal.
- Två prov hängde på slumpen i vem som går var: mjölnarens middag (`src/city/bread_board/tests.rs`) och pajförsäljerskans eftermiddag (`tests/checkpoints/pie_basket.rs`). De säger nu vad som får hända, inte vad som råkade hända.
- `LONGER_M` i `crates/cathedral-sim/src/round/city_tests.rs` är 155 i stället för 150: den platta stadens väg att jämföra med blev kortare. Den klättrande stadens vägar är lika långa som förut.
- **Sparningar från den platta staden går inte att ladda,** men de från den klättrande går.

Utskriften ligger i `scripts/folk/indata/facit-blad.txt`.

## 3. Vad som är kvar

1. **Spelets egna prov på 55:s näten.** Jag har inte kört dem. Ett tal är uträknat och inte provkört: 19 i `src/city/foundations/tests/doors.rs`, för dörren till `omb_f0031` står på den upphöjda kanten i The Cut. Sedan `scripts/gator/mask.py`.
2. **Bilder:** `cut-syd` och `cut-mitt` klockan 10 till 11 med 1 000 extra, för grupperna vid bodarna (`BOOTHS` i `scripts/bake_resident_groups.py`), och innanför Wool Gate, där sex av de hundra ärendena nu går förbi packsadlarna. Ingen har sett något av det i spelet. Från 54 har bild inte sett brädorna vid `omb_f0276` (171; −72), `omb_f0296` (245; −321), `omb_f0054` (−195; −331) och `omb_f0015` (−231; −125).
3. **Ärendenas fart mäts på datorn.** Över 0,3 ms per bildruta tas de bort. Spaken är `CATHEDRAL_NO_VISITS=1`.

## 4. Så bakar man i molnet

Inget Blender och inget grafikkort. **Exporten och `mask.py` behöver LFS-filerna** i `assets/places/` och `assets/city/`, och `mask.py` programmet `zstd`. Kör dem därför i byggtråden. `baka.sh` klarar sig med pekarfilerna: `uv` hämtar paketen, omkring tio minuter, 2 GB, en tråd.

```sh
cargo test export_collision_footprints -- --ignored --nocapture   # 1. skriver hindren och sakerna vid dörrarna
cargo test the_wagons_go_through_nothing_that_stands_in_the_streets  # 2. vagnarna mot det nya. Rött: ägaren flyttar hindret
bash scripts/folk/baka.sh SHA                                     # 3. bakar två gånger och kontrollerar
uv run --script scripts/gator/mask.py && uv run --script scripts/gator/mask.py --check   # 4. gatstenen
cargo test --workspace && cargo test --workspace -- --ignored slow::   # 5. sviten, med nya tal, se nedan
```

**SHA är en commit med förra byggets nät,** för nästa bygge alltså en där 55 är inne. `git log -1 --format=%h SHA -- assets/world/navigation.json` ska då ge `52eee105` eller en senare bakning. Checka in de fyra nätfilerna, `collision_footprints.json`, `door_props.json` och `places.json` och `homes.json` om de ändrats, tillsammans med talen i proven.

**Läs utskriften.** `scripts/folk/indata/facit-blad.txt` är den senaste, och `facit-55.txt` den från 55. **Pröva gärna i förväg,** innan formerna är packade: skriv deras `thing`-rader i `assets/places/NAMN.tsv` i en egen arbetskopia och kör `baka.sh` där. Så hittades tre startplatser i 55 i tid.

| Ska stå | Står det något annat |
|---|---|
| `same` | checka inte in, leta felet |
| ingen rad med `something shuts`, `no way of 150 m` eller `nobody in the streets can come to` | inget är skrivet. Raden säger vilken dörr eller plats det gäller. Ägaren flyttar hindret, sedan börjar man om från steg 1 |
| `0 taken out`, `lost: 0` | läs raderna under och `omvagar.py`. Blir en väg mer än 30 m längre ska ägaren öppna en passage |
| ingen rad med `a company by a booth, has no room`, och `rg_cut_112`, `_117`, `_165` och `_169` finns i båda näten | en ny form i The Cut står på bodens plats. Flytta gruppen i `BOOTHS`, högst 3 m i taget, så att den står kvar vid en öppen bod |
| `houses that have lost their people: gate_river_1, gate_river_2, gate_stone_1`, vars dörrar ligger bakom portarnas blad och aldrig går att öppna | hindret tar ett annat hus sista platser, och dess dörr går inte att öppna. Flytta hindret |
| `nav_numbers.py`: omkring 200 flyttade nummer | normalt. En rad om `shelters.json` eller om en kodrad som verkligen menar en nod måste rättas |
| `gardar.py`: 0 för nära, i båda städerna | **det vanligaste felet när något nytt ställs ut.** Några centimeter: `python3 gardar.py --flytta` i `scripts/folk/indata`, sedan `uv run --script scripts/shut_streets.py` (**inte** `baka.sh`, som lägger tillbaka de gamla näten), sedan `gardar.py` igen. Avstånd 0: vägen går rakt igenom något, leta felet |
| `kolla.py`: 0 saker som en väg rör vid, ingen rad med `hjul` | lägg sakens namn i `NOT_THERE` i `scripts/door_props.py` och baka om. Här prövas **bara** sakerna vid dörrarna |
| `spalter.py`: 0 i den platta staden. I den klättrande bara 106 och 2592 till 2594, som inte finns där | ett tunt hinder har fallit mellan två rader av rutor, trots `between_the_rows`. Leta felet där |
| `ut.py`: 0 stängda, och bara `amt4p` utan väg | flytta hindret eller gårdens öppning. `amt4p` står i kyrkan, och kopian av vägsökningen saknar kyrkans gångar |
| `gris_prov.py`: 9 av 9 hemma, 0 fel | `grisvag.py` visar vilken gris som fått en ny väg och vilka saker som stod i den gamla |
| `bellfoot_prov.py`: `roda: 0` | något står i Bellfoot-gången. Två röda med `git-lfs` i raden: hämta `assets/places/bellstand.bin` (6 MB) |

**Tal i proven som ändras vid varje bakning:**
- **`avtryck.py` skriver tre tal.** Det första och det tredje är den platta och den klättrande staden i `crates/cathedral-sim/src/nav/navigation_tests.rs`. Det i mitten är `checkpoint.geometry` i `src/smart_actors/local_engine.rs`.
- **`tal.py`** ger platserna i `src/smart_actors/home_doors/tests.rs` (`count, distant`, nu 6824 och 24), rummen i `ROOMS` i `crates/cathedral-sim/src/street_surface/tests/city.rs`, och 989 och 932 i `src/city/home_doors/tests.rs`. Ändras 989 gäller det också `src/city/footings/tests.rs` och `src/city/foundations/tests/doors.rs`.
- **Simuleringens prov går i båda städerna sedan 2027-01-01,** och några tal är olika i dem: `LONGER_M` i `round/city_tests.rs` (bara den platta), törsten i `checkpoints/seated.rs` och försäljningen i `checkpoints/pie_basket.rs`. `checkpoints/whole_day.rs` går en hel marknadsdag mot murar, köer, vagnen och regnet, och säger vem som fastnat och var.
- **Skriv aldrig in ett tal bara för att provet ber om det.** Säger `tal.py` något annat än provet är det ett fel att hitta.

## 5. Fällor

1. **Utgå alltid från förra byggets nät.** Bakningen läser filerna den skriver över, så ett misslyckat försök smittar nästa. `baka.sh` lägger tillbaka dem.
2. **Kör inte hela bakningen för att något nytt har ställts ut.** Den bygger nätet från början, och då fick en tunna vid en dörr grannen att gå en annan gata: 13 prov röda.
3. **En sak 38 cm från vagnens spår** fällde provet om vagnarna. Raden `hjul` stod i utskriften, och jag läste förbi den.
4. **Bakningen vet inte allt som står i staden,** till exempel gödselhögarna. Därför får ingen en plats där ingen stod förut.
5. **Petronel driver grisarna till brunnen, och två vägar dit skiljer sig 5 cm.** En liten ändring får två grisar att springa in i varandra.
6. **Kör aldrig `bake_homes.py` utan `--doors`,** och aldrig `--ignored` utan `slow::` eller provets eget namn.
7. **Från startplatsen till en gatunod får det vara högst 30 m** längs öppen mark, annars kommer personen aldrig ut.
8. **Positionsspår visar folk ute på natten som spelet gömmer inomhus.** Jämför med en bild innan du kallar det ett fel.
9. **Provet om vad som står på gatorna stannar vid det första felet.** I 54 visade det ett, och det fanns sex. `gardar.py` visar alla. Trädkronor och annat över huvudhöjd finns inte i exporten men räknas i provet: bakningen läser dem som `thing` i `assets/places/*.tsv`, och 55:s nya platser måste därför ha sina hinder där.
10. **Användaren spelar med 1 000 extra invånare** (`CATHEDRAL_EXTRA_NPCS=1000`), förvalet är 0. Prova båda.

## 6. De som börjar dagen nära nya hinder

Startplatsen är `spawn_location` i `lore/characters/*/ID_*.json`. Där måste det vara 35 cm fritt åt alla håll, och med 61 cm är platsen säkert öppen i nätets rutor om 25 cm. `scripts/murfot/personer.py` prövar norra och östra muren före bakningen. `ut.py` prövar alla 519 i båda städerna. **Den som äger hindret flyttar det, inte personen.**

| Vid | Person (x; z) |
|---|---|
| Bellstand, innanför stängsel | `p0091` Clemence Quern (155,8; −467,2), 0,64 m fritt, ut genom (145,5; −448,5): **26,3 m av 30** i den platta staden · `p008e` Warin Tarn (78,8; −467,0), 0,63 m fritt, ut genom (76,4; −449,9): **20,6 m av 30**. Räknat på 55:s nät. Blir det för långt måste öppningen flyttas närmare |
| Bellstand, övriga | `p004d` Renn Rusk (−173,2; −460,2), 0,64 m fritt · `p009d` Grigor Sedge (342,4; 182,8), 0,70 m · `p007q` Jos Ashe (344,8; 43,8) · `p00ay` Colm Dunn (337,6; −166,1) · `p00ax` Pin Wren (335,9; −193,5) · `p00aw` Osanne Wren (330,8; −292,2) · `p003y` Segwin Sark (−54,2; −460,2) · `p004w` Ewart Mott (−26,2; −460,2), 0,64 m · `p001u` Tobin Toll (−82,2; −453,2) |
| Wickmarket | `p006x` Gile Wren (323,8; 295,8), **minst plats av alla, 0,50 m** · `e7mil` Bertran Hobbe (−348,2; −12,2), i stallets tomma fack · `p007o` Warin Wren (330,8; 211,8) · `c3wnk` Dunstan Crake (−278,6; 336,8) · `fc2hb` Cobb Hobbe (−340,5; 155,8) · `g5brt` Bertran of the Ox (−347,2; −137,7) · `p0046` Renna Kern (197,4; 336,8) |
| Kyrkans gård, i 54 | `p009u` Grigor Pike (218,8; −243,2): 26,3 m ut genom grinden i den platta staden. Flytta inte grinden längre bort |

**Wickmarkets hinder** ligger i `scripts/murfot_soder/indata/hinder-55-soder-form.tsv` på `vertical/t10-murfot-soder-55`. Bellstands räknas fram av `scripts/murfot/hinder.py` på `vertical/t10-murfot-55`. **Grisarnas väg** till Renn Crakes dörr (`omb_i0520`) går nära wickmarkets handkärra vid (−341; 30), och `gris_prov.py` prövar den.
