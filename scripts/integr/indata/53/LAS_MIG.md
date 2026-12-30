# Bygge 53

Skrivet 2026-12-29 13:26 av integr. **Gren `vertical/t0-bygge-53`, spetsen `23d144092e4e675f3892921894c3198b6c2da398`,** ovanpå 52 (`2ae3ac022ec0aa944bc9e52210e7f149722b2c46`, grön). Order 13:25: `bara-bygg` när 52:s svit och bilder är klara, inte före. Rättningar i 52 slås in här också.

**Inslaget:** tanners portar och gators kalk (`3d2672a269235aefe4d4708539d7ed221ec73cba`, bilds ja i 1098). Folks dokument `9682e5f` (1112). Gators `bury` `2313156` (1114). **På väg:** inget anmält.

- **gator, `bury` (1048, 1074, 1094, 1114): `2313156413b95576f4d869c4e48bc1d35d3f732d`** på `vertical/t10-bury-53`. `the_cut.bin` `a63a7f36…`, `east_cut_to_bell.bin` `d0bb8cb5…` (132 trianglar kvar till taket), `harne_road.bin` `5a70928d…`: står i `PACK53`. Kör `city::fronts`, `city::afar`, `city::window_candles`.
- **folk, byten i grupperna och de 80 ärendena (1064, 1117, 1129): `8f9a13ffb588dbcc2bdb33f9cc8bc620a7e47ef9`, inslagen.** Spak `CATHEDRAL_NO_VISITS=1`: mät bildrutan i release med 1 000 extra klockan 10, högst 0,3 ms, annars bort. Mät starten (80 sökningar i nätet). `natprov` med 0 extra ska vara exakt som i 52. Håll ögonen på `a_real_local_departure…`. Bild kör `synliga.py` på nya spåret: minst 60 % på 002, 003 och 005.
- **bild, gryningens dis (1126, 1129): `a230b249a149a58b6b0e51d0c0e2544a8b4262fd`, inslagen.** Prov `the_haze_grows_light_as_soon_as_the_sky`. Bilds `jobb53-bild.json` är uppdaterad.
- **tanners, alla fyra stadsportarna (1081, 1092, 1101, 1105): `6c8b8c92a2a6593bd71ff39506948891222897c0`** på `vertical/t10-gates-53`, har 52 vid `40ed4ca` i sig. **Ersätter `08156858` (1088).** `gates.bin` = `5f6fcbb3104aab749efa26e2489000869684e558639cb58587df4da0be68979d`. Inga hinder ändrade. Mät raderna `-matt` med och utan `CATHEDRAL_OLD_GATES=1`, högst 0,2 ms per port. Kameror med spak i egen kolumn: `/home/ran/tmp/cathedralbevy/underlag/evidence/norrport/kameror-53-portarna.tsv` (44 rader).
- **gator, kalkdamm i Stone Gate och på landsvägen (1093, 1096, 1098):** `vertical/t10-kalk-53`, `3d2672a269235aefe4d4708539d7ed221ec73cba`. Prov `the_lime_lies_under_the_stone_gate`, spak `CATHEDRAL_NO_RUTS=1`. Bilds extra kamera: `tp 385 1.00 97 90 -4`.
- **figurer (1120), om det är lätt:** taggig skarv i nacken på `p006l` på 30 cm håll, där huvudets hud möter den inre halsen i en ljusare ton.
- **bild, diset i skymningen (1118, 1121): `0a75db137c0f6d5cf4809cfcd6038654f60aff86`, inslagen.** Prov `the_haze_is_not_blue_under_a_golden_sky`, ändrade tal i `no_band_lies_between_the_land_and_the_sky`. Kör `weather::` och `scene::`. Bilder: `game-0-53-skymningsdis` i `/home/ran/tmp/cathedralbevy/underlag/evidence/terrang/bild/61-bygge-53/jobb53-bild.json`.

## Måste rättas i 53 före develop (1134, 1135)

- **tanners, stenarna på marken i Stone Gate:** räfflorna, tröskeln och bågen blir inte våta (`city.limestone` finns inte i `reactive_materials`; bild föreslår `city.paving`). En fjärdedel mörkare och ojämnare även torra. Sotet runt gluggarna hälften så starkt, i ränder.

## BILDS DOMAR OM 53

- **Portarna, murstumparna, Wool Gates mur, sotet, kalken, träbron: JA** (1135, 1157). Hällarna och springan mellan bladen går till 54.
- **Gryningen: JA** (1139). **Promenaden: JA** (1145).
- **De 80 ärendena: JA** (1166). **Gränsen vid 120 m: håller inte 53, rättas i 54** (1171).
- **Rågen: JA** (1178), en femtedel mörkare i 54.
- **Kvällsdiset: JA** (orkestratorn 18:59). Mätt: 19:28 (84, 92, 96), 19:50 (60, 68, 76), 19:59 (48, 58, 72), inom två till tre steg från bilds räkning i 1139.

**BILD: HELA 53 ÄR DÖMT, KLART FÖR DEVELOP NÄR FARTEN ÄR MÄTT** (1181).

**53 ÄR FÄRDIGFOTOGRAFERAT OCH LÅST PÅ `23d144092e4e675f3892921894c3198b6c2da398` (orkestratorn 18:59).** Release `/home/ran/tmp/cathedralbevy/underlag/evidence/integr/bevis/53d-release`, sha256 `dde03a8d6d2b…`, `prova.sh` grön på den 19:13. **Kvar: fartmätningen natten till 2026-12-31** (`matning53.json`, `mat53`).

## 53 MED RÖSTERNA (2026-12-30 05:54)

**`c2e07412b108d665ebf0ced3b940e6f62937e2a7`** på `vertical/t0-53-till-develop-3` = `23d1440` + develop `85b592e` + startaren med rösternas nyckel (`f6d7c28`). **Koden är inte densamma som den provade `23d1440`**, så den behöver egen svit, release och `prova.sh` före nattens mätning. Den SHA:n är den som mäts och går in.

## NY ORDER 17:27: EN SVIT PÅ ALLT

**Spetsen `23d144092e4e675f3892921894c3198b6c2da398` har del 1, råg, dis och del 2 med folks bakning.** Reserv, del 1 utan del 2: `5b518f8e57141beeafd103030214dfeb656fe313`.

1. `s53c-1-bara-bygg`, och `game-0-53c-0-export`: sha256 ska vara `fb17ade2952c5fac9f2d1558f08fb122065cf50dacd88d1d0f909a3c04d132df`. **Stämmer den inte: stoppa del 2.**
2. `s53d-hela-sviten`. Faller den på något som bara hör till del 2: kör reserven för sig.
3. `natprov` 0 och 1 000, `prova.sh`, en sparning från 52 (gör den med 52e-release, ladda med `spelspar`).
4. **Efter portarna och FÖRE `h-arenden`: `game-0-53d-k-kvarteren`** (order 17:35): en bild var 60:e meter längs de fyra gatorna innanför stadsmuren och de två bostadsgatorna, klättrande, dag, 1 000 extra. **Bild ger kamerorna.** Kön går i bokstavsordning, så `h` skickas först när `k` har startat.
5. Bilder: `g-portarna-om` (samma kameror, plus `stone-genom` och `river-genom` utifrån), `f-murar`, `d-rag`, `e-diskvall`.

## Ersatt: orkestratorns beslut 17:0x om 1135: två delar, en svit för varje

1. **Utseendet:** tanners våta hällar, Wool Gates mur och sotet, och bilds råg på natten. Slås in först, `s53c-hela-sviten`. **Den SHA:n är 53 om del 2 inte håller.**
2. **Murstumparna bort** i Stone Gate (353,5; 91,0) och River Gate (−357,0; −84,0), med folks bakning ovanpå: bygg, exportera hindren (`export`-rad som i `game-0-natbak-2-export`), folk bakar, sedan `s53d-hela-sviten`, `prova.sh` och `natprov` igen.
   - **Folks råd (1137):** behåll murens indelning i bitar, ta bara bort det som ligger i öppningen: 3 block ut, 1 in. **ERSATT AV 1140: fyra block bort (rad 365, 366, 558, 559), inget in**, `ecfb57a8539a3a9bf06e747d57c356c7e3fc742a`, filen ska ha sha256 `fb17ade2952c5fac9f2d1558f08fb122065cf50dacd88d1d0f909a3c04d132df`. Folk bakar ovanpå den, jag exporterar som kontroll. Egen incheckning från tanners, utan annat som flyttar hinder.
   - **Jag:** bygg den SHA:n, sedan en `export`-rad (`export_collision_footprints`). **Bort ur hinderfilen:** (351,0; 81,0; 355,6; 93,1), (350,6; 73,1; 355,2; 85,2), (−359,1; −86,1; −354,5; −74,1). **In:** (350,6; 73,1; 355,1; 83,2). Skiljer något mer är det fel.
   - **Folk:** bakar bara den mark som öppnas, en dryg halvtimme från exporten. Sparningar från 52 ska gå att ladda: **prova det** (`CATHEDRAL_LOAD` av en sparning från 52e).
   - **FOLK HAR BAKAT (1142): `4aa84b5ef1456bd24502273160c322aaffd4e2ca` på `vertical/t3c-53-murar`**, med tanners del 2 i. 49 m² ny mark, inga stängda rutor, alla noder och avtryck oförändrade. Egen svit `s53d-hela-sviten` efter att `s53c` är grön. Sedan export (`fb17ade2…`), `prova.sh`, `natprov` (får skilja lite vid portarna), och en sparning från 52 som laddas.
- **Till 54:** hela stadsmuren i den nya stenen.

## Inslaget i del 1

- **tanners, del 1 (1140): `0e8c49894188c1491cbf2b8f33c52976e2f3733b`.** Hällarna (`Stuff::flags` i `tally.rs`), Wool Gates mur, sotet. `gates.bin` `aca63032…`. Nya prov: `what_lies_in_the_ground_is_of_a_stone_that_gets_wet`, `the_wall_past_the_wool_gate_has_the_stone_of_the_gate_outside_its_own`. Bilder: `/home/ran/tmp/cathedralbevy/underlag/evidence/norrport/kameror-53-murar.tsv`.
- **bild, diset på kvällen (1139): `d2ab1f837151775013db07aafaa09713d9eb24ef`.** Kör `weather::`. Omtag: jobb `e-diskvall` (två rader). Gryningen har ja. Den vågräta linjen (1138) går till 54.

## På väg

- **bild, rågen (1135, 1136): `c455cf682a11593cde7a9100d224427a534c8280`, inslagen.** Kör `city::rye`, `city::afar`. Jobb `d-rag` i `jobb53.json`.
- **tanners:** platser med fri sikt mot portarna på 115–125 m.
