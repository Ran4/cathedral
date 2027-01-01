Status: 2027-01-01 · **byggt och provkört i molnet, sett i stadens färdiga former utan spelet. Inte sett i spelet, inte mätt.** Ligger ovanpå bygge 58
(`ae17abf1`) och ska in i bygge 59.

# M1E · Husen runt katedralen och bort mot Tallage

Gradine och stora trappan har haft fronter sedan M1A. Husen på de andra sidorna av katedralen, och längs de tre gator som går därifrån mot Tallage, var fortfarande
släta. Här får de fronter, och sexton av dem en egen sak som hör ihop med den som bor där.

## Vad som saknades

| Fil | Gata | Väggar nu |
|---|---|---:|
| `south_service` | söder om katedralen, med trapporna ner | 9 |
| `south_service_low` | vidare bakom det södra tvärskeppet | 4 |
| `north_service` | norr om katedralen | 6 |
| `weigh_north_lane` | gränden från vågen norrut | 5 |
| `tallage_to_gradine` | från Tallage upp mot Gradine | 5 |
| `needle_foot` | nedre änden av The Needle, tre meter bred | 4 |
| `apse_lane` | bakom koret | 4 |

Det blir 37 väggar på 35 hus, för `omb_i0412` och `omb_f0172` står i hörn och har två var.

**`omb_i0065` har ingen front.** Huset står bakom `omb_f0444` och `omb_f0445`, och ingen gata ser väggen.

## Hus, vem, vad

Personerna, hemmen och det som står under "Läst" kommer ur `assets/world/homes.json` och `lore/characters`. Sakerna är **påhittade**.

| Hus | Vem, läst | Vad, påhittat |
|---|---|---|
| `omb_i0497` | Ansel Hobbe, 64, leder klockringarna och är stendöv | **Ett klockhjul i rött och vitt på väggen.** Ingen knackar hos honom: man drar i repet, och då ser han från sin stol att hjulet går |
| `omb_i0224` | Averil Hobbe, 19, Ansels dotter, ringare och hans öron | **Klockrepen på tork** över två stänger, vart och ett med sitt ullgrepp i klockans färger |
| `omb_i0275` | Hamel Crake, 61, Provost of the Rite | **Kyrkans ljusstumpar i längdordning bakom ett galler** med lås. En fattas |
| `omb_i0330` | Aubin Sedge, 34, proctor | **Mynta i lådor över hela fronten,** uppvuxen mellan fönstren |
| `omb_i0068` | Tobin Brant, 76, målade tavlor | **Ett altarskåp med öppna vingar runt det egna fönstret** |
| `omb_i0447` | Segwin Sedge, 33, mäklar laster | **Ett burspråk som är en låda,** uppspikad upp och ner, med lådans märken |
| `omb_i0193` | Lise Ashe, 77, skötte hus åt andra | **En spricka från gaveln till dörren, sydd med röd tråd.** Nålen sitter kvar |
| `omb_i0353` | Sibbe Pike, 16, Taper | **En sol av förgyllda ribbor** runt gavelfönstret |
| `omb_i0382` | Gile Pike, 24, säljer pilgrimsmärken på trappan | **Ett stort tennmärke bakom en gardin,** och under den syns två simfötter och en svans |
| `omb_i0560` | Osanne Rud, 32, skomakare | **Ett stuprör av stövelskaft.** Det sista har foten kvar |
| `omb_i0136` | Sible Mott, 27, grå skrivare med grå rock | **Huset har rock,** av filt, med slag upp i gaveln, knappar och lock över fönstren |
| `omb_i0396` | Havise Dorn, 58, Praelucent | **Ett vitt karnap i två våningar med guldspira,** och böneskrifter knutna vid det |
| `omb_i0109` | Ede Rud, 5, springer ärenden och letar efter bägaren som de äldre har gömt | **Tre kritpilar som pekar åt var sitt håll.** Bägaren hänger i gaveln |
| `omb_i0480` | Sibbe Rud, 46, stampare och änka | **Två klubbor från en stamp,** den ena med ny sula |
| `omb_f0174` | Dunstan Hook, 61, har burit brandhaken till varje larm | **En röd tavla med stege och hakar,** och en målad plats för den som han aldrig lägger ifrån sig |
| `omb_f0139` | magasin | **En bal som har fastnat mellan två hus** i gränden |

De andra husen har vanliga fronter ur gatornas verktyg: bodar, balkar, burspråk, luckor, lyftbommar. `omb_i0411`, som är härbärge, har sängarna i en öppen svalgång.

Det är stora former och färg, och inte fler småsaker på bjälken under våningen. Ingen av de sexton finns på någon annan gata i 58.

## Hur det är gjort

* **Det egna:** `scripts/tally/precinct.py`. **Husen:** `PRECINCT` i `scripts/tally/streets.py`. **Marken:** `scripts/tally/ground/`.
* **Två tillägg i `fronts.py`:** den importerar `precinct`, och en gata kan ha `drips`, som säger hur mycket längre ut än sina tegel regnet tar slut på ett tak. Det
  behövs där ett hus har sitt tak över grannens, `omb_i0480` över `omb_i0302`. Alla äldre gator ger samma former som förut (`prov/samma.py`, räknat).
* **Katedralens egen kod är orörd.**
* **Inga hinder, inget nytt material, ingen ny textur, ingen ny person.** 4 565 hinder med och utan fronterna. Gångvägarna bakas inte om.
* **Minsta fria höjd,** räknat i båda städerna: 2,60 m över gatan, och 3,92 m under det som hänger i en lyftbom.
* **Två hus har redan en trappa till en balkong** som staden har byggt (`src/city/spans/yard_stairs.rs`), `omb_i0275` och `omb_i0136`. Deras fronter börjar en våning upp, så att
  trappan får stå, och över trappan är väggen tom.
* **Spak:** `CATHEDRAL_NO_FRONTS=south_service,south_service_low,north_service,weigh_north_lane,tallage_to_gradine,needle_foot,apse_lane`.
* **Packa om:** `blender --background --python scripts/tally/pack.py -- --fronts GATA`, och sedan `scripts/tally/feet.py GATA`.

## Räknat

| Fil | Nära | På håll |
|---|---:|---:|
| `south_service` | 21 518 | 2 251 |
| `south_service_low` | 8 773 | 946 |
| `north_service` | 15 146 | 1 148 |
| `weigh_north_lane` | 12 022 | 813 |
| `tallage_to_gradine` | 11 657 | 877 |
| `needle_foot` | 11 694 | 732 |
| `apse_lane` | 6 956 | 550 |

Hela staden, i spelets egna prov 2027-01-01, med fronterna och utan dem (spaken):

| | Utan | Med | Gräns |
|---|---:|---:|---:|
| Från Wickmarket, trianglar | 2 838 339 | 2 836 019 | 3 230 000 |
| Från The Cut, trianglar | 1 986 820 | 1 986 128 | 2 320 000 |
| Meshar | 4 296 | 4 408 | 5 000 |

**Prov i molnet:** av stadens och vädrets prov (`city::` och `weather::`) är 975 gröna. Två gick inte att köra, för att `street_relief.ktx2` och `road_supply_routes.png` inte var hämtade, och ingen av
dem rör fronterna. Spelets andra prov, de långsamma och simuleringens är inte körda. Det görs när bygge 59 slås ihop.

**Sett:** alla 37 väggar i den klättrande stadens färdiga former (`scripts/afar/README.md`), från platser där folk går. Terrassmurarna döljer en del av `omb_i0330`, `omb_i0560`, `omb_i0447` och
`omb_f0093`. Inget av det staden redan har vid väggarna går in i fronterna, utom att hörnet på `omb_f0093` tar i krönet på terrassmuren med några centimeter.

## Till bygge 59

1. **Slå inte ihop `assets/places/roofs.tsv`.** Kör `scripts/roofs/plan.py` en gång när alla fronter är inne, med **riktiga `.bin` i `assets/places`**, framför allt `drapers.bin`. I 58 är tabellen räknad med
   den som pekare, så de sex tyghallarna har fått rader där som ingen läser, och sexton andra hus fick andra tegel, kupor eller gavlar än de skulle ha fått. Här är det rättat, så
   74 hus skiljer mot 58: 35 av dem har fått fronter.
2. `src/city/fronts.rs`: `STREETS` +7.
3. `src/city/fronts/tests.rs`: `RULES` +7, skyltar under fronter 13 till 15 (+2, `omb_f0172` och `omb_i0495`), `omb_i0411` i listan över svalgångar, armen `"omb_f0172" | "omb_i0412" => 2`, och de sju
   namnen i `a_street_can_be_left_out` och `a_front_has_the_colour_of_its_house`.
4. `src/city/window_candles/tests.rs`: `clerks` +10.
5. `scripts/tally/streets.py`: `PRECINCT` och dess plats i `STREETS`.

## Kameror

Höjden är över gatan, men vinklarna är räknade i den klättrande staden. Kör dem där.

| Vad | `tp` |
|---|---|
| Ljusstumparna, `omb_i0275` | `tp -74.8 0.95 28.1 -104.8 59.6` |
| Klockhjulet, `omb_i0497` | `tp -72.7 0.95 83.6 -23.3 34.3` |
| Klockrepen, `omb_i0224` | `tp -73.9 0.95 4.9 -105.4 58.7` |
| Myntan, `omb_i0330` | `tp -70.9 0.95 56.1 98.5 1.3` |
| Altarskåpet, `omb_i0068` | `tp -68.6 0.95 12.1 70.9 13.3` |
| Lådan, `omb_i0447` | `tp -74.2 0.95 -7.0 61.6 28.1` |
| Sprickan, `omb_i0193` | `tp -74.7 0.95 -26.7 135.9 36.3` |
| Stövlarna, `omb_i0560` | `tp -72.7 0.95 -100.5 117.3 10.2` |
| Solen, `omb_i0353` | `tp -75.6 0.95 -58.3 -112.3 52.7` |
| Märket, `omb_i0382` | `tp -75.9 0.95 -70.1 -79.8 52.6` |
| Rocken, `omb_i0136` | `tp 75.2 0.95 -3.8 -149.5 14.7` |
| Karnapet, `omb_i0396` | `tp 68.4 0.95 -12.0 -94.2 11.6` |
| Pilarna, `omb_i0109` | `tp 37.8 0.95 -107.7 -25.7 20.7` |
| Klubborna, `omb_i0480` | `tp -124.5 0.95 42.3 -82.7 57.5` |
| Brandtavlan, `omb_f0174` | `tp -57.0 0.95 140.8 164.6 43.9` |
| Balen, `omb_f0139` | `tp -132.0 0.95 129.0 71.1 16.5` |

## Kvar

1. Bilder ur spelet, dag, kväll och regn, i båda städerna.
2. Fartmätning: högst 0,2 ms per plats, med spaken ovan.
