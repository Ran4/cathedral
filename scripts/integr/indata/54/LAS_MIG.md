# Bygge 54, sista varvet · integrs lista

Uppdraget: `/home/ran/tmp/cathedralbevy/underlag/state/opus-orkester/uppdrag/54.md`. Bilds underlag: leverans 1145. Skapad 2026-12-29 17:35.

**Grund:** `vertical/t0-bygge-54` lagd 17:40 på 53, `23d144092e4e675f3892921894c3198b6c2da398` (`s53d` grön). **Spetsen nu: `b7db93e232281e91ccd05922d4b860e868b89dc9`** (med develop `85b592e`, rösterna och 53:s nya spets, 05:5x; före det `f77e7fa`). Slå in med `slaIn54(gren, sha, text)`.

| | Vad | Ägare | Läge |
|---:|---|---|---|
| 1a | Öppna fälten i öster, (235; −237) och (266; −251) | tally | |
| 1b | Öppna fälten i väster, (192; 327) | maren | förslag 1174, bild JA 1175 (skorsten 9,5 m, stängerna i knippen). Kod 2026-12-30 eftermiddag |
| 2 | Fronterna som nät (`CHANGE_M`), himlen genom ett tak | tally, först | |
| 3 | Hela stadsmuren och tornen i portarnas sten | tanners | förslag 1214, **väntar på orkestratorns fyra svar**. WIP går inte att bygga. Leverans ett par timmar efter ja. `wall.bin` 15,5 MB. Inga nya hinder |
| 4 | Folk på The Cut norrut och bakom Wickmarket | folk | väntar på `game-0-53d-h-arenden` |
| 5 | Himlen i klart väder, linjen i diset | bild | **1153 och 1154, solskivan, `492ee32`, inne**, läsaren fann inget säkert fel, sista raden är inte läst · 1152, `dd3f53abb2eec830fc8005b7fad1bbf1a5ee42f9` på `vertical/t0-himmel-54`: **inne, orkestratorn ja 17:56.** `fair_clouds.ktx2` `d1ea5f97b69a…` måste följa med. Kör `weather::`. Spak `CATHEDRAL_BARE_SKY=1`. Jobb: `/home/ran/tmp/cathedralbevy/underlag/evidence/terrang/bild/62-bygge-54/jobb54-bild.json` |
| 6 | Långa kala väggar | gator | 1147: tar över `vertical/t10-cut-wickmarket`, inga nya hinder. Förslag 12:00 |
| 7 | Räfflornas mitt i Stone Gate (1143 B); **hällarna 3,0 / 1,0 / 0,60 och slaglist över springan i Stone och River Gate (1157); den enkla formen 18 cm in, gluggarna och de brädfodrade fälten på håll (1171)** | tanners | |
| 8 | Skarven i nacken, stegen genom kjolen | figurer | **inne 1151, `225015a0a68b75d30a33c999b09da1c49dd6ed0e`.** `bodies.bin` `b265ae3bb708…` hör ihop med `clothes.wgsl`. Kör `figures`, `portrait_tests`, `itch`, `wall_rest`, `seated`, `lanterns` |

**Tider:** förslag i Blender 2026-12-30 12:00 · kod 2026-12-30 22:00 · folk bakar en gång · svit och bilder 2026-12-31 · mätning natten till 2027-01-01.

**Mitt i ordningen:** 1a, 1b och 3 rör hinder eller stora filer. Slå in allt som bara är utseende först, sedan allt med hinder, sedan EN export och EN bakning. Kontrollera packfilernas sha256 vid varje inslagning.

## Folks krav inför bakningen (1146)

- Tally, maren och tanners ger folk en rad per plats senast 22:00 den 30: hus som flyttas eller försvinner, nya hinder, gatans smalaste ställe (1,6 m, 3,2 m för vagnar), var folk ska stå.
- **22:00: export från mig med ALLT i 54.** Bakning och leverans till 23:30. En hel bakning: sparningar från 53 och tidigare nekas i båda städerna (orkestratorn beslutar).
- **`h-arenden`:** 1× från klockan 07 (så är jobbet skrivet), räkna 10:00–11:30 för sig, skriv ut `phase` (`visiting` = på ärende).

## Kontrollera att molnbilden följer med (orkestratorn 17:56)

`assets/textures/fair_clouds.ktx2`, sha256 `d1ea5f97b69a1477de0aba2b51e74e6498b8603220a75e9a8a9acb803cc88e95`, 2 960 717 byte. Saknas den står öppningsbilden kvar i 20 s vid varje start.

- [x] LFS: raden i `.gitattributes`, pekaren i fe6b4f1 och filen i lagret stämmer (17:57).
- [ ] I första planen för 54: `sha256sum INT/plan/s54…/trad/assets/textures/fair_clouds.ktx2` ska ge samma summa, inte en pekare på 131 byte.
- [ ] I första spelkörningen: `[opening]` ska inte stå kvar i 20 s, och loggen ska inte säga att bilden saknas.
- [ ] Vid byte av provspelet: `byt_program.sh` kopierar hela `assets`. Kontrollera summan i `/home/ran/tmp/cathedralbevy/provspel/program/assets/textures/` efteråt.

## Orkestratorn 18:1x: 54 behåller sitt omfång

Tre fält, murens sten, himlen, gavlarna, nätet, nacken. **Ringen innanför muren blir 55** (`/home/ran/tmp/cathedralbevy/underlag/evidence/integr/plan/55/LAS_MIG.md`).

## Sakerna vid dörrarna i exporten (1166, 1168)

Folk skriver en egen lista i `export_collision_footprints`. **Innan jag kör:** `/home/ran/tmp/cathedralbevy/underlag/evidence/integr/plan/terrang-stegvis/spel_jobb.sh.mall`, raden `export`, släpper bara fram `collision_footprints.json`. Lägg till den nya filen på samma sätt.

## Bilder som ska tas om i 54

- De åtta gränskamerorna ur `/home/ran/tmp/cathedralbevy/underlag/evidence/norrport/kameror-53-murar.tsv` (117 och 122 m), plus samma kontroll av den nya stadsmuren.
- Bilds `game-0-54-himmel`, figurers `upp-003` och `p006l`, kvarterens tre fält, bellstand mot taket.

## Folks saker vid dörrarna (1176)

- **Provbyggt och exporterat 19:04 (1182):** kompilerar, 1 064 saker, högst 3,5 cm från folks räkning. Spelets fil: `/home/ran/tmp/cathedralbevy/underlag/evidence/integr/bevis/game-0-54-1-export/export-hinder/door_props.json`.
- WIP `5588039322e7e9a99c88f7ec8974761371b132a4` på `vertical/t3c-54-saker`. **Inte inslagen i 54.** Tre prov i `door_props/tests.rs` faller tills näten är bakade.
- 133 saker ryms inte och ställs inte ut. Baket skriver dem i `navigation.json`, så ett varv räcker 22:00.
- Punkt 4 (The Cut): `4ec4d4418851f3e141b1ed545995d94f3d92aeb4` på `vertical/t3c-54`, efter det här.

## Bilds kartor och råg (1178), inne

`72787bf935eaea81cf233aed45c5d50f9110fe59`. Kör `route_boards`, `hung_lanterns`, `city::rye`. Bildjobb `game-0-54-kartor` i `jobb54-bild.json`. **Rågen i 53: JA** (1178).

## Till tanners i 54, från 1181

Muren närmast valvet i Stone Gate är mörkare på håll än muren utanför (`bort-1935`), fanns inte i 53b. Tas med formen på håll. Bild vill ha listan över de 133 saker som försvinner, och hellre behålla en där flera står i samma gränd.

## Prov

- `s54-2-snabba` på `f77e7fa7682e46371f21dd01fa1e000bded1f65f` (figurer 1151, bild 1152–1154 och 1178): 3 593 gröna, 0 röda. Långsamma prov och folks saker återstår.

## Ur 1185 (folk), att göra efter mätningen

- **Ny SHA `73df3394949f55a34a20392854210fb0ef7d8848`** på `vertical/t3c-54-saker` ersätter `5588039`. Kör samma exportjobb på den. Tre rader fler i `door_props.json` (katternas två tunnor, hönans), allt annat ska vara som i 1182. Folk provbakar på den före 22:00.
- 143 och 144 saker ställs inte ut, inte 133.
- **Punkt 4:** `b0eb20b020c5fe7a92734efc6b1ca7b5e8bd2304` på `vertical/t3c-54`. Inte kompilerat. Går ihop med sakerna.
- Tally: `d12ec1e` på `vertical/t10-54-oster` är WIP, **slå inte in den** förrän 1a är levererad.

## Ordningen i kväll (1146, 1185, 1209)

1. **22:00** allt med hinder inslaget (tally 1a, maren 1b, tanners muren, folks saker och punkt 4). Bygg, exportera hinder och dörrsaker i ett jobb.
2. Folk bakar båda städerna, till omkring 23:30.
3. **Efter bakningen:** gator kör `scripts/gator/mask.py` (den läser `navigation.json`), med marens `PLOTS` om gator säger ja. Annars ligger gatsten genom ruinen och odlingarna, och den gamla genvägen kvar.
4. Hela sviten, `natprov` (skiljer: hel bakning), release, `prova.sh`. Klart före 00:50 om det ska mätas i natt.

**Exporten på dagen (1210):** 54 med rösterna + folks `73df339` kompilerar, 1 067 dörrsaker, hindren oförändrade.

## Öppna ytor (1211, gator)

Var och en skriver sina ytor i `scripts/gator/plots.tsv` under egen rubrik. **Ingen checkar in `assets/city/streets_*.ktx2` förrän efter bakningen:** gator kör `mask.py` en gång för alla. Kommer en gren med egna `streets_*.ktx2` tar jag inte dem. Gators kod som läser filen kommer i en egen SHA: in före 22:00.

## Tanners (1214)

Portarnas rättningar (hällarna, slaglisten, fönstren på håll) är klara och kommer i samma leverans som muren. Kameror: `/home/ran/tmp/cathedralbevy/underlag/evidence/norrport/kameror-54-muren.tsv` (33). Mätspak: `CATHEDRAL_OLD_WALL=1`.

## Tally 1a (1219, 07:30): den lilla kyrkans gård i nordost

**Bild: JA till alla sex (1220), med två ändringar i formen (krönet, trädet). Orkestratorn har inte svarat.** `607cc55` på `vertical/t10-54-oster` är WIP: slå inte in. Vid ja kommer kod och 38 hinder per stad före 22:00, alltså i samma export som sakerna vid dörrarna. Grigor Pike (`p009u`) börjar dagen innanför muren och behöver en väg ut i folks bakning.
Bildjobb: `/home/ran/tmp/cathedralbevy/underlag/evidence/tally/bygge54/kameror-1a.tsv`. 48 700 trianglar nära, 1 177 på håll, byte vid 110 m. Punkt 2 (fronternas formbyte) kommer för sig i förmiddag, bara utseende: den går att slå in direkt.

## Provbakningen (1218)

13 röda på `eeb60ef`. Ny provbakning från folk: kör om bara de tretton. Läs röda prov med `/home/ran/tmp/cathedralbevy/claude-1000/s/962308477669/scratchpad/failures.py`.

## Bilds och folks svar (1220–1226)

- **Tally 1a:** ja från bild. Grigor Pike behöver ingen egen väg (1226).
- **Tanners stadsmur:** ja från bild (1221) med tre ändringar: kuporna bort, lagningarna i trappsteg, spjutspetsarna.
- **Gators väggar, punkt 6:** ja från bild till alla fyra (1224), glaset mörkare, ramen och bågarna ändras. `ac59531` på `vertical/t10-vaggar-54` är ett förslag, inte leverans. Punkt 4 byter sten på **alla** terrassmurar och stora trappans sidor: fartmät och ta bilder vid stora trappan också. Inga hinder.
- **Folks saker vid dörrarna:** ja från bild (1222). Ny provgren `77b80384` (1226), svit `s54-6-hela-sviten`.
- Allt ska vara kod klart klockan 22.

## Gators öppna ytor (1227): INNE

`7a80e9b` på `vertical/t10-ytor-54` är inslagen som `3106837a`. Shadern och `streets_*.ktx2` hör ihop. Marens fyra och tallys tre ytor ligger i `plots.tsv`: **stryks tallys gård ska dess tre rader bort.**
**Ordning i kväll:** alla hinder in → export → folks bakning → `uv run --script scripts/gator/mask.py` (omkring 2 min, en gång) → snabba prov → svit. Nytt prov: `the_stone_ends_at_open_ground`.

## Andra provbakningen (1228)

5 röda på `77b80384`: grisen, de tysta gatorna, hissens två poster, sömmerskans väg, pajkorgen. Hela sviten igen på folks nästa SHA.

## Orkestratorns ord 2026-12-30 08:09: användaren är vid datorn

Kartor och himmel går klart. Därefter **högst en tung sak i taget: inga spelkörningar bredvid byggen, och bara de bilder som 54 behöver för kvällen.** Muspekaren kontrolleras före varje spelkörning (`forSpel()`), och svaret skrivs i lägesfilen.

## Tally punkt 2 (1230): INNE

`379a376` inslagen som `afbb3a0d`. Fronterna byter form på en gång, gavlarna slutna bakifrån, 28 packfiler. Snabba prov (`city::fronts`, `city::afar`) efter folks svit. **Mät i natt:** `upp-017`, X02 och Harne Road. Kameror: `/home/ran/tmp/cathedralbevy/underlag/evidence/tally/bygge54/kameror-2.tsv` (`2-ga`, `2-kvall`, `2-cinder`).

## Tredje provbakningen (1229)

`66f171bd`: `s54-8-hela-sviten` skickad 2026-12-30 08:20. Slås inte in.

## Program raderas efter tre dagar

Användarens regel 2026-12-30: `*-program` försvinner automatiskt efter tre dagar. Behövs ett längre (till exempel som "före" i en bildjämförelse): skriv namnet i `/home/ran/tmp/cathedralbevy/underlag/state/opus-orkester/bevakning/behall.txt`. Releaserna är kvar.

**Tredje provbakningen: helt grön** (3 677, `s54-8-hela-sviten`, 1231). Samma sätt (`shut_streets.py`) i kväll på hela 54:s export.

## Maren 1b (1232, 08:37): fälten i väster, levererade

`a093e53` på `vertical/t10-vasterfalt-54`, 70 hinder per stad. Går ihop med 54 (`afbb3a0d`). **Inte inslagen i 54 än:** hindren kräver bakning. Först prov på `vertical/t0-prov-54-hinder` = `7279dbe3` (54 + folks tredje prov + maren): `s54-10-snabba`, sedan export till folk.
- Väntade röda utan bakning: `west_field::tests::everybody_walks_round_what_stands_here`, `the_cut_collides_exactly_the_riser_and_the_bollards`, det långsamma `no_walkable_cell_is_solid`, kanske `names_are_seen_along_the_streets_and_not_through_the_terraces`.
- `scripts/roofs/plan.py` körs om sist, när tally och de andra är inne. `mask.py` efter bakningen.
- Mät: `CATHEDRAL_NO_WEST=1`, `CATHEDRAL_NO_FRONTS=west_field`. Kameror i 1232.

**Maren 1b INNE i 54** på orkestratorns ord: `863127bf`. `s54-9-snabba` (utan maren) var helt grön, 3 631. `s54-10-snabba` går på 54 med maren: tre väntade röda. `roofs.tsv` räknas om en gång, sist.

## Tally 1a (1233, 08:40): kyrkans gård, levererad

`67f14e4` på `vertical/t10-54-oster`, 38 hinder per stad. Går ihop med 54 (`863127bf`). **Inte inslagen i 54 än:** väntar på orkestratorns ord. Ligger i provgrenen `vertical/t0-prov-54-hinder` = `17dca587` (54 med maren + folks tredje prov + tally).
- Väntade röda utan bakning: `what_stands_on_the_street_is_in_nobodys_way`, `the_cut_collides_exactly…`, det långsamma `no_walkable_cell_is_solid`.
- Mät: `kv-OM-03`, `kv-OB-02` med och utan `CATHEDRAL_NO_FRONTS=parish_close`, taket 0,2 ms. Kameror: `/home/ran/tmp/cathedralbevy/underlag/evidence/tally/bygge54/kameror-1a.tsv`.
- Fronterna `omb_f0290` till `0295`: bara om de hinner, annars 55.

**Tally 1a INNE i 54** på orkestratorns ord: `304ec85d`. Det ändrade provet (löv, gräs och det under 22 cm) är godkänt av orkestratorn. Provgrenen `vertical/t0-prov-54-hinder` = `e58c843f` = 54 + folks tredje prov.

## 08:46: folks kod INNE i 54

`f33d8fa` och `609cff7` på orkestratorns ord. 54 = `81db8281`. `s54-10-snabba` (med maren): 3 röda, två väntade och `a_light_to_the_yard_does_not_count_over_the_cut` 108 mot 105, till maren i 1236. Provgrenen `66c721fd` = 54 + folks nät från i morse: `s54-11-snabba`, sedan export.
**Tanners och gator lägger inga hinder.** Stämmer det är bakningen på den här exporten den slutliga. Kontroll i kväll: exportera igen från sista spetsen och jämför sha256 med den här.

## Tanners stadsmur (1240, 08:59): INNE i 54

`082c6de` inslagen som `b221cec1`: hela ringen, Reed Posterns torn, portarnas rättningar. Orkestratorn har svarat ja på 1214. Inga hinder. **Först `s54-12-riktad`** (`city::wall_stone`, `gates`, `gate_fires`, `wall_ground` och antalet nät), när bilderna av fälten är klara. Sedan hela sviten med folks nät.
**Antalet nät:** gränsen är 4 000. Skriv upp talet.

## Nattens mätplan för 54 (efter 53 och taken)

Sju minuter per varv ungefär, fyra varv, allt i samma jobb i release med 1 000 extra. **Ändring för ändring med spak:**

| Vad | Spak | Platser | Gräns |
|---|---|---|---|
| Stadsmuren | `CATHEDRAL_OLD_WALL=1` | `mur-insida`, `mur-luft`, `mur-utifran` | 0,2 ms |
| Himlen | `CATHEDRAL_BARE_SKY=1` | `jobb54-bild.json: matning`, tre platser | 0,2 ms |
| Fälten i väster | `CATHEDRAL_NO_WEST=1` + `CATHEDRAL_NO_FRONTS=west_field` | X09, VF-stad | 0,2 ms |
| Kyrkans gård | `CATHEDRAL_NO_FRONTS=parish_close` | kv-OM-03, kv-OB-02 | 0,2 ms |
| Gators väggar (om de hinner) | `CATHEDRAL_NO_FRONTS=cinder_west_cross`, `=dawn_bearer_wall` | ner-014 till 016, stora trappan (stenbytet) | 0,2 ms |
| Tallys formbyte | ingen spak: 53 mot 54 | upp-017, X02, Harne Road | 0,2 ms |

## Bilds dom i spelet (1243, 09:14)

Fälten i väster **JA** (maren ändrar sten, eldstad och märke), kyrkans gård **JA** (tally ändrar murarnas gula och hällarna), fronterna `omb_f0290`–`0295` **JA** (tally, inga hinder), formbytet **JA** i stillbild. Allt före 15:00.
**Ta om efter ändringarna:** `X09`, `VF-ruin`, `VF-kok` dag och 20:00 · `kv-OM-03`, `1a-brunn` dag · `VF-in` med `hold KeyW 0.6`, `VF-upp` med `hold KeyW 1.2` (8 m/s) · brädorna med lägre kamera · bytet vid 110 m på båda sidor om gränsen (`1a-hall`) · `2-cinder` när tally gett en ny plats. Tillsammans med stadsmurens 37.

## Stadsmurens prov och bilder (09:16)

`s54-12-riktad` på `b221cec1`: 47 gröna av 47, 0 varningar. **3 745 nät av högst 4 000,** 7,0 miljoner unika trianglar, 4 110 hinder för spelaren. **55 får bara 255 nät till.** Bilder: `game-0-54b-4-muren` på `54-12-program`, 45 stycken.

## Gators väggar (1244, 09:20): INNE i 54

`a01328c` inslagen som `59a8464e`. Inga hinder. `STREETS`/`RULES` 28, `YARDS` 6. **Ny sten på alla terrassmurar och stora trappornas sidor, utan spak:** mät som 53 mot 54 vid stora trappan. Tal som gator räknat för hand står i 1244.
**Bildjobb:** `ner-014`–`016`, muren 12, 16, 20 och 23:30 (375 s från 21:00) och i regn, stora trappan dag och regn.
**Allt som var planerat till 54 är inne**, utom folks nät, marens och tallys ändringar ur 1243 (före 15:00) och tallys fronter `omb_f0290`–`0295`. `roofs.tsv` räknas om sist (`east_wall_road` ur `TOLD`).
