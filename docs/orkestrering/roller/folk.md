# folk · överlämning · 2026-12-30

Jag äger gångnätet i båda städerna, hur invånarna går, vagnarnas spår, reglerna för var folk står och simuleringens fart per bildruta. **Till 55 återstår en sak: baka om näten när koden för muren är inne.** Då kommer också grupperna vid bodarna i The Cut med, av sig själva. Resten är klart.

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

Beskrivet i `features/runt_sakerna_vid_dorrarna.md`, `arenden_mellan_klockorna.md`, `gangvagarna_bakas_om.md`, `ingen_star_i_nagon.md` och "After a change" i `scripts/terrain/README.md`.

## 2. Läget

**`vertical/t3c-54-nod`, `80c5eee1a42cc8ae4d163eb13254a598c2d13282`:** näten för 54 och `scripts/folk/`. Den ersätter `vertical/t3c-54-nat`. Integr kör sista sviten på den och slår in den i 54 på datorn. All annan kod från mig är redan inne i 54. **Slå aldrig in `vertical/t3c-54-prov*`,** det är bara prov.

| Räknat på 54:s nät | Platt | Klättrande |
|---|---:|---:|
| Ställen där en väg går runt något nytt | 412 | 590 |
| Längsta nya omväg mellan två dörrar | 10 m | 13 m |
| Hus där inget folk får plats | 0 | 0 |

**Sviten på näten strax före** (`066e22f`) hade ett enda fel i gångnätet, vid kyrkans gård (1252). Det är rättat i den här grenen, och sista sviten är inte körd när det här skrivs.

## 3. Vad som är kvar

1. **54, på datorn:** sviten, en sista export som jämförs med `collision_footprints.json` i grenen, och `scripts/gator/mask.py`. Bild har inte sett brädorna vid `omb_f0276` (171; −72), `omb_f0296` (245; −321), `omb_f0054` (−195; −331) och `omb_f0015` (−231; −125).
2. **55, bakningen: avsnitt 4.** Först när 54 är i develop och alla 55:s grenar är hopslagna. **Bellstands och wickmarkets grenar går inte att kompilera förrän deras `assets/places/wall_*.bin` och `.tsv` är incheckade.** Ägarna packar dem i Blender. Marens fronter (`vertical/t10-mittemot-55`) och gators gata ställer inget i vägen. Metoden är godkänd av orkestratorn, och användaren har godkänt att äldre sparningar nekas.
3. **Folk vid bodarna i The Cut, skrivet till 55** (`claude/project-thread-6ivpav`): tio platser i fyra grupper, `BOOTHS` i `scripts/bake_resident_groups.py`. **De finns i spelet först när näten är bakade.** Till dess är `people_stand_by_the_booths_of_the_cut` i `residents/turns/tests.rs` rött, med flit. Provbakat på 54:s mark: alla tio får plats i båda städerna, inga vägar ändras. På samma gren går sex av de hundra ärendena förbi packsadlarna innanför Wool Gate (`STREETS` i `residents/visits.rs`, åtta gator), och det kräver ingen bakning. Ingen har sett något av det i spelet.
4. **Ärendenas fart mäts på datorn** med 53 och 54. Över 0,3 ms per bildruta tas de bort. Spaken är `CATHEDRAL_NO_VISITS=1`.

## 4. Så bakar man i molnet

Inget Blender och inget grafikkort. **Exporten och `mask.py` behöver LFS-filerna** i `assets/places/` och `assets/city/`, och `mask.py` programmet `zstd`. Kör dem därför i byggtråden. `baka.sh` klarar sig med pekarfilerna: `uv` hämtar paketen, omkring tio minuter, 2 GB, en tråd.

```sh
cargo test export_collision_footprints -- --ignored --nocapture   # 1. skriver hindren och sakerna vid dörrarna
cargo test the_wagons_go_through_nothing_that_stands_in_the_streets  # 2. vagnarna mot det nya. Rött: ägaren flyttar hindret
bash scripts/folk/baka.sh SHA                                     # 3. bakar två gånger och kontrollerar
uv run --script scripts/gator/mask.py && uv run --script scripts/gator/mask.py --check   # 4. gatstenen
cargo test --workspace && cargo test --workspace -- --ignored slow::   # 5. sviten, med nya tal, se nedan
```

**SHA är develop när 54 är inne.** `git log -1 --format=%h SHA -- assets/world/navigation.json` ska ge `80c5eee` eller en senare bakning för 54. Ger den `034a688` saknas en rättning. Checka in de fyra nätfilerna, `collision_footprints.json`, `door_props.json` och `places.json` och `homes.json` om de ändrats, tillsammans med talen i proven.

**Läs utskriften.** `scripts/folk/indata/facit-54.txt` är den från 54.

| Ska stå | Står det något annat |
|---|---|
| `same` | checka inte in, leta felet |
| ingen rad med `something shuts`, `no way of 150 m` eller `nobody in the streets can come to` | inget är skrivet. Raden säger vilken dörr eller plats det gäller. Ägaren flyttar hindret, sedan börjar man om från steg 1 |
| `0 taken out`, `lost: 0` | läs raderna under och `omvagar.py`. Blir en väg mer än 30 m längre ska ägaren öppna en passage |
| ingen rad med `a company by a booth, has no room`, och `rg_cut_112`, `_117`, `_165` och `_169` finns i båda näten | en ny form i The Cut står på bodens plats. Flytta gruppen i `BOOTHS`, högst 3 m i taget, så att den står kvar vid en öppen bod |
| `houses that have lost their people: none` | hindret tar husets sista platser, och dess dörr går inte att öppna. Flytta hindret |
| `nav_numbers.py`: omkring 200 flyttade nummer | normalt. En rad om `shelters.json` eller om en kodrad som verkligen menar en nod måste rättas |
| `gardar.py`: 0 för nära, i båda städerna | **det vanligaste felet när något nytt ställs ut.** Några centimeter: `python3 gardar.py --flytta` i `scripts/folk/indata`, sedan `uv run --script scripts/shut_streets.py` (**inte** `baka.sh`, som lägger tillbaka de gamla näten), sedan `gardar.py` igen. Avstånd 0: vägen går rakt igenom något, leta felet |
| `kolla.py`: 0 saker som en väg rör vid, ingen rad med `hjul` | lägg sakens namn i `NOT_THERE` i `scripts/door_props.py` och baka om. Här prövas **bara** sakerna vid dörrarna |
| `ut.py`: 0 stängda, och bara `amt4p` utan väg | flytta hindret eller gårdens öppning. `amt4p` står i kyrkan, och kopian av vägsökningen saknar kyrkans gångar |
| `gris_prov.py`: 9 av 9 hemma, 0 fel | `grisvag.py` visar vilken gris som fått en ny väg och vilka saker som stod i den gamla |
| `bellfoot_prov.py`: `roda: 0` | något står i Bellfoot-gången |

**Tal i proven som ändras vid varje bakning:**
- **`avtryck.py` skriver tre tal.** Det första och det tredje är den platta och den klättrande staden i `crates/cathedral-sim/src/nav/navigation_tests.rs`. Det i mitten är `checkpoint.geometry` i `src/smart_actors/local_engine.rs`.
- **`tal.py`** ger platserna i `src/smart_actors/home_doors/tests.rs` (`count, distant`, nu 6830 och 24, med bodarna 6840 och 24 på 54:s mark), rummen i `ROOMS` i `crates/cathedral-sim/src/street_surface/tests/city.rs`, och 988 och 931 i `src/city/home_doors/tests.rs` (med bodarna 989 och 932 på 54:s mark). Ändras 988 gäller det också `src/city/footings/tests.rs` och `src/city/foundations/tests/doors.rs`.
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

Startplatsen är `spawn_location` i `lore/characters/*/ID_*.json`. Där måste det vara 35 cm fritt åt alla håll. `ut.py` prövar alla 519 i båda städerna. **Den som äger hindret flyttar det, inte personen.**

| Vid | Person (x; z) |
|---|---|
| Bellstand, innanför stängsel | `p0091` Clemence Quern (155,8; −467,2), ut runt (145,5; −448,5) och (142,6; −448,4) till noden (142,5; −444,9): **27,7 m av 30** · `p008e` Warin Tarn (78,8; −467,0), ut runt (76,4; −449,9) och (69,8; −450,0) till noden (68,6; −446,8): **27,3 m av 30**. Räknat rakt mellan de punkterna. Blir det för långt måste öppningen flyttas närmare |
| Bellstand, övriga | `p004d` Renn Rusk (−173,2; −460,2), 60 cm fritt · `p009d` Grigor Sedge (342,4; 182,8) · `p007q` Jos Ashe (344,8; 43,8) · `p00ay` Colm Dunn (337,6; −166,1) · `p00ax` Pin Wren (335,9; −193,5) · `p00aw` Osanne Wren (330,8; −292,2) · `p003y` Segwin Sark (−54,2; −460,2) · `p004w` Ewart Mott (−26,2; −460,2) · `p001u` Tobin Toll (−82,2; −453,2) |
| Wickmarket | `p006x` Gile Wren (323,8; 295,8), **minst plats av alla, 0,50 m** · `e7mil` Bertran Hobbe (−348,2; −12,2), i stallets tomma fack · `p007o` Warin Wren (330,8; 211,8) · `c3wnk` Dunstan Crake (−278,6; 336,8) · `fc2hb` Cobb Hobbe (−340,5; 155,8) · `g5brt` Bertran of the Ox (−347,2; −137,7) · `p0046` Renna Kern (197,4; 336,8) |
| Kyrkans gård, i 54 | `p009u` Grigor Pike (218,8; −243,2): 26,3 m ut genom grinden i den platta staden. Flytta inte grinden längre bort |

**Wickmarkets hinder** ligger i `scripts/murfot_soder/indata/hinder-55-soder-form.tsv` på `vertical/t10-murfot-soder-55`. Bellstands räknas fram av `scripts/murfot/hinder.py` på `vertical/t10-murfot-55`. **Grisarnas väg** till Renn Crakes dörr (`omb_i0520`) går nära wickmarkets handkärra vid (−341; 30), och `gris_prov.py` prövar den.
