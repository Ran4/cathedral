Status: 2027-01-02 · Historik. Arbetet är klart, se [vertikalitet.md](../vertikalitet.md). Så stod det 2026-12-20: Bellfoot verifierad på `82d1af7` med oförändrad mark. Gradine, kommande inkopplingar och privata bakprov kräver separat samordning.

# M2 · En stad i körbara steg

M2 äger `/home/ran/src/rust/cathedralbevy/src/city/mod.rs`, delade typer, byggordning, material, batcher,
dörrar, väder i `/home/ran/src/rust/cathedralbevy/src/weather/cover.rs`, rörelse i
`/home/ran/src/rust/cathedralbevy/src/controller.rs`, konsumenter i `/home/ran/src/rust/cathedralbevy/src/scene.rs`, sim,
plan, bakning, delade tester och verifieringsjobb. Ägaren skriver sin egen
modul, dess undermapp, egna prov och sin delspec. Ingen import mellan
parmedlemmars moduler. Samordna mot en namngiven revision genom
orkestratören innan någon ägares kod tas in. Samma startordning i
`build_city` och provets `built_collision_world`. Inga tomma spelanrop.

## Låst ordning

| Tillfälle | Innehåll | Måste visas innan nästa steg |
|---|---|---|
| 1 | M1B Bellfoot inklusive reservationer, med M2:s lokala koppling. `14d18b6` ger trappan. `3be1ffd` korrigerar exportjämförelsen. M2 inkopplat i `534c330`. Typ i testet korrigerad i `ccd5ba0`, här `3cf9134`. | Båda huvudlinjerna och retur, väder bara här, B01/B02, skydd och äldre sparning. Hela markexporten oförändrad. |
| Efter 1 | Efter separat klartecken tar M2 sex Original på samma godkända Bellfoot-binär. Sex separata starter, 075 torr från start. Håll de äldre sex med våt 075 åtskilda. | Bildägaren granskar före inkoppling av bildspråket. Efter dess egna prov tas nya föreunderlag i Original inför husbytet. |
| 2 | M1A med M1B:s frågor före formvalet. | H11, H01, H05, H15, V01, X01, X02, C01 och E03. Jämför fästpunkter, ljus, tak och exakt samma avtryck. Upprepa tillfälle 1. |
| 3 | M3B med egna väggsnitt och bevarad Saint Maren. | I04/I05, I07/I10/I11, R03, Edes rutt, dörrar, krita och oförändrad mark. Upprepa tillfälle 1–2. |
| 4 | Frys gemensam bas inklusive M1A:s verkliga fasader. Prova Gradine ensam och Gaunt ensamt i var sin privat kopia av samma bas. | Ägarmärkt diff per kontur, cell, grafkant, sparning, sikt och öppning. Först samråd även om privat ombakning. |
| 5 | Privat gemensam provbakning på samma bas. Först efter nytt klartecken en enda slutbakning för bägge. | Exakt härledning ur delproven. Komplett spel, gamla och nya sparningar, två vägar, väder, full verifiering och bildomprov. Ingen revision med inaktuell karta. |
| 6 | M4A följt av M4B, båda fristående från steg 1–5. | Omprov av slutet på Cut respektive verkstadsgården. M4A oförändrad mark. M4B kräver egen konturkontroll och separat bakning. |

Mellan varje tillfälle jämför M2 både mot närmast godkända revision och mot
M0. Ta de berörda rörelse-, syn-, väder-, service- och sparproven nedan, kör
ordinarie arbetsyteprov och visa före/efter för ägaren och annan granskare.
Stoppa vid sidoeffekt, isolera sista ingreppet och gör om provet före
fortsättning. Använd arbetsytans båda sviter vid acceptans. Håll varje
incheckad revision körbar. Integrera aldrig en gren under pågående jobb
som läser basen, källan eller byggytan.

## M1B · gång och fria volymer

`/home/ran/src/rust/cathedralbevy/src/city/walking_levels.rs`, analys `742bc2f`, första layout `5c6f283`.

```rust
pub(super) fn reserved_edge(id: &str, edge: usize) -> Option<(f32, f32)>
pub(super) fn intersects_clearance(xz: &[[f32; 2]], lo_y: f32, hi_y: f32) -> bool
pub(super) fn bellfoot(stone: &mut MeshData, boards: &mut MeshData,
    iron: &mut MeshData, collision_world: &mut CollisionWorld) -> ()
pub(super) fn gradine(commands: &mut Commands, meshes: &mut Assets<Mesh>,
    materials: &CityMaterials, collision_world: &mut CollisionWorld,
    face_at: impl Fn(&str, usize, f32, f32) -> Option<Vec3>) -> ()
pub(super) fn rain_surface(x: f32, z: f32) -> Option<(f32, crate::weather::CoverMaterial)>
```

Kanter är nollbaserade, s i meter från första hörnet på ursprunglig kant.
Y är världshöjd. Kantlängder i den faktiska f32-planen är 9,12401295 och 9,57608128 m.
Klipp före val av fästpunkter och i M1A:s `face_at` vid hörnet. Acceptera
avrundningen på 1–2 µm, avvisa verkliga överskridanden. Pröva
konvexa XZ-delar, slutna Y-intervall med kontakt och hela rörelsens svep,
även luckor och grannars tak. Trappans fria volym följer varje steg och
den sneda bron. Vid intrång omprövas formen före inkoppling.

| Hus | Kant och s | Gångyta → fritt till | Fästen Y | Annan dörr |
|---|---|---|---|---|
| omb_i0499 | 1, 0–9,124014 | 4,14 → 6,49 | 2,70–3,90 | 3 → 3820 |
| omb_i0027 | 1, 1,70–9,576083 | 4,14 → 6,49 | 2,70–3,90 | 2 → 2566 |
| named_bellstand_tower | 2, 13,70–22 | 8,71 → 11,06 | 8,10–8,50 | 0 → 656 |

**Bellfoot.** Ersätt i `build_bellfoot_passage` blocket från mynningens
stolpar till och med övre vaktdörrens beslag med `bellfoot`, inklusive
bindbjälkar. Värden behåller väggar, takbrädor, bakdörr, lyktor, anslag och
batchslut. Återställ penslar. Stolpe 329 sänks från Y 3,85 till 2,26,
med samma XZ. P03 och P04 på X 40,50 stannade i M0 vid Z −162,948 och
−164,052. Gå efteråt rakt upp och ned även här, lika väl som på X 41,40
i P06/P07. 42 stigningar till Y 8,71. Mellanplan 4,20. Gå båda hållen
genom sidoreturen, förbi fönster X 42,25 med indrag för X > 41,55 och
Z < −176,25. Nå Z −175,86 på båda provlinjerna. Skilj vaktpanelen från
dörr 656. Pröva P01/P08, X 33 under returen med 3,20 fritt och X 28
bredvid (P11/P12). Skydda torgets noder 481, 562, 565, 566, 568 och 4669.

**Gradine.** Anropa `gradine` exakt en gång efter Bellfoot med
`|id, edge, s, y| forms.face_at(id, edge, s, y)`. Kräv alla fästen före
första mesh eller solid. Y 4,14, fri undersida 3,70 vid bron. Från
(−25,50 / 159,70) till (−37,25 / 162,38) och vidare på Z 161,18–163,58.
Behåll takfot +1,23 från ursprungsmuren på i0027. Kvar 0,5897 m vid
brohörnet, 0,1962 efter 0,352 m utvidgning i båda axlarna.
G07/G08 längs, G15 under, G16/G17 upp, G18 förbi. Prova båda trappfötterna
till motsatt sida utan lägeshopp. Kontrollera nod 467, stånd, dörrar,
gårdsplan, riktning mot rosen och fortsatt markväg. I `91f3782` och
`b925614` ingår sju `city::walking_levels::tests::market`. Verifiera tio
fästen på kant 1 vid s 0,85 och 7,90 på i0499 samt 2,20, 4,90 och 8,35
på i0027, samtliga på både Y 2,70 och 3,90. Prova att den sista punkten
saknas. Inget ska lämnas halvvägs byggt.

## M1A · husens utsida

`/home/ran/src/rust/cathedralbevy/src/city/house_forms.rs`, analys `ed23188`,
kod `d008b38`, underlag `89303d6`. Före inkoppling lås även J61–J69
med tre bilder per sträcka i morgonljus. Följ verkliga positioner.
Använd `city::house_forms::tests` och en separat integrerad genomgång
med `walking_levels::reserved_edge` och `walking_levels::intersects_clearance`
direkt. Redovisa berörda hus för M5 med gamla och nya höjder, grannskap
och bevarade dörrkanter.

```rust
pub(super) fn plan(city: &CityPlan, doors: &HashMap<String, usize>,
    reserved_edge: impl Fn(&str, usize) -> Option<(f32, f32)>,
    intersects_clearance: impl Fn(&[[f32; 2]], f32, f32) -> bool) -> HouseForms

// HouseForms
pub(super) fn get(&self, id: &str) -> Option<&HouseForm>
pub(super) fn face_at(&self, id: &str, edge: usize, s: f32, y: f32) -> Option<Vec3>

// HouseForm
pub(super) fn eave_y(&self) -> f32
pub(super) fn refine_openings(&self, openings: &mut [Vec<FacadeOpening>]) -> ()
pub(super) fn emit_shell(&self, building: &Building, tint: [f32; 3],
    openings: &[Vec<FacadeOpening>], walls: &mut BTreeMap<WallKind, MeshData>,
    roofs: &mut BTreeMap<RoofKind, MeshData>, frames: &mut MeshData,
    timber_frames: &mut MeshData) -> ()
pub(super) fn for_each_band(&self, openings: &[Vec<FacadeOpening>],
    visit: impl FnMut(&[[f32; 2]], &[Vec<FacadeOpening>])) -> ()
pub(super) fn ridge(&self) -> Option<[Vec3; 2]>
pub(super) fn roof_y_at(&self, x: f32, z: f32) -> Option<f32>
pub(super) fn ground_top_y(&self) -> f32
pub(super) fn add_upper_colliders(&self, world: &mut CollisionWorld) -> ()
```

1. M2 skapar en plan i `build_city` efter `door_edges()` med M1B:s båda
   frågor. `get` gäller endast ändrade hus. M1A ger `face_at` även för
   oförändrade värdar med befintliga utkragningar och hål. Vid bandbyte
   gäller övre bandet. Utanför kant eller på en öppning ges `None`. M2
   gissar aldrig fästet.
2. I `build_buildings` ger `eave_y` gräns för öppningsplanen. Kalla
   `refine_openings` före skärning. `emit_shell` ersätter gamla vägg-,
   timmer- och takanrop för de ändrade husen. Efter `homes.mark` anropar
   M2 `for_each_band` med `add_facade_openings_on`. Samma omräkning av
   kant, höjd och s för skal, glas, luckor, rum, dörrblad och
   `candles.record`. Gamla vägen kvar för övriga hus.
3. Bevara antal och frön för murstockarna från ursprunglig nock, även vid
   15 m-gränsen. Sätt dem på verklig nock, krön +1,38 och rök +1,50.
   Rymmer den dem inte, ändra formen. Kontrollera 1 230 och 251 rökande i
   samma läge. `roof_y_at` ger högsta träff även över sidotak vid
   väderkartans uppbyggnad. Undvik husloop per bildruta.
4. Registrera markprismat på ursprunglig plats i ordningen till
   `ground_top_y` med exakt gammal XZ. `add_upper_colliders` får komplettera
   endast helt över 1,81 och utanför fria volymer. Säkerställ att även
   överhäng, inåtgående hörn, undersidor och Y vid takfot stämmer.
5. Undanta namngivna särbyggen, ugnen i0363 och lås kattaken f0170, f0436,
   f0164, f0232 tills fästena följer. Följ 988 rörliga dörrblad, 364 hem
   med fönsterpar och 49 med enbart nedervåning, nod 939 och vägvisarna.
   Prova beslag och fullt luckslag, 1,5 m bakom glas, tvättens båda ändar,
   galleriupplag, skyltarmar, rörlig last, spelmannens fönster och krita.
   Lås en värd om konsumenten fortfarande antar gammal form.

## M3 och M4 · ägarnas byggsteg

```rust
// gaunt, ilvane och sluice
pub(super) fn adapt_openings(building: &Building, openings: &mut [Vec<FacadeOpening>]) -> ()
pub(super) fn wall_cuts(building: &Building, cuts: &mut [Vec<FacadeOpening>]) -> ()

// gaunt, ilvane, sluice och coswald
pub(super) fn build(commands: &mut Commands, city_meshes: &CityMeshes,
    meshes: &mut Assets<Mesh>, materials: &CityMaterials, plan: &CityPlan,
    collision_world: &mut CollisionWorld) -> ()

// endast gaunt
pub(super) fn add_house_colliders(building: &Building, min_y: f32, max_y: f32,
    world: &mut CollisionWorld) -> ()

// gaunt och coswald, motsvarande pub(super) i sluice
pub(crate) fn rain_surface(x: f32, z: f32) -> Option<(f32, crate::weather::CoverMaterial)>
```

Anropa bara för rätt hus direkt efter `plan_facade_openings` före
`jetty_bands`. Bevara ett fält per ursprunglig kant, `along` i meter och
`center_y` i världshöjd. Vanliga öppningar efter `adapt_openings` styr
glas, ljus, dörrar och luckor. Ge `wall_cuts` en separat kopia av dessa
enbart till väggbygget. Egen smyg får ett enda avslut. Kontrollera
ytterkanter, överlapp, normaler och täta hörn på båda sidor om varje snitt
med verkliga trianglar. Pröva tomma och fyllda listor samt främmande hus.
Kalla `build` en gång per plats i `build_named_details` med stadens
material och `spawn_batch`.

**M3B** `/home/ran/src/rust/cathedralbevy/src/city/ilvane.rs`, `aca4321`, `aa0ac2a` och `566be88`.
Kör 14 `city::ilvane::tests`, I04–I07, I10/I11, I12–I22 samt den
sammanhängande promenaden I23 från port till glugg. Töm ordinarie öppningar på
alla fyra kanter hos `named_ilvane_chapel` och `named_anchorhold`, inklusive
dörr på kant 2 respektive 1. Behåll dörrdata och noder 721/642.
Ersätt de tre gamla Ilvane-lådorna i `build_charnel_and_ilvane_details`.
Behåll Saint Marens dörr och överliggare, båda vedstaplarna och säckarna.

| Väggsnitt | Kant och s | Y |
|---|---|---|
| Kapell | 0 och 2 hela 34 m, 3 hela 51 m, 1 endast 0–15 och 34,75–51 | 0–6,75 |
| Cell | 0 från 2,25 till 8, 1 hela 19 m, 2 från 0 till 5,75. Kant 3 kvar dold. | 0–3,60 |

Behåll gavlar, tak och solider. Glugg s 9,50 över plan kritsten Y 1,46,
tät rygg och indragen hylla. Kontrollera ljus och skugga även i sned vy.
Två besökare ska kunna stå samtidigt som någon går förbi. Bevara 555/559,
Edes väg 7899–559–642 och Aldiths hörsel. Rita, läs och sudda på avsedd
yta i privat spel. I11_1 är en positionskontroll vid nod 559.

**M3A** `/home/ran/src/rust/cathedralbevy/src/city/gaunt.rs`, `bc738ba`, `2a5e453` och `1507ae3`.
Tolv egna geometriprov och ett ruttprov efter bakning. Bara `named_gaunt_house`
och `named_ferrant_house`. Filtrera Gaunt 4–5 och fönstret på 5 vid
Z 7,215 / Y 5,20. På Ferrant berörs bottenfönster på 1 från s 8,
0 från s 12 och 2 till s 8,5. Behåll skylt och dörrar 681/683,
332 och 522, hönan, tunnan, kattaket, råttstråket och hörseln på 20 m.
Lastficka på 5 vid Z 4,60–8,40 bakom Y 0,36, djup 1,45 till Y 5,85.
Galler vid Z 10,10 ovan Y 0,72, tät rygg.

Ersätt endast Gaunts `add_footprint_colliders` på dess plats i ordningen
med `add_house_colliders(building, base_y, eave_y + roof_height, world)`.
Under Y 3,30 ersätt (−158,70 / −5,90) → (−166,80 / −5,90) →
(−166,80 / −7,00) med (−158,70 / −5,90) → (−159,80 / −7,00) →
(−166,80 / −7,00). Ovanför gäller originalet. Inget andra markhinder.
Prova båda böjarna med svept kropp och sikt från ytterkant i bägge
riktningarna. A12_2 och A15_2 stannar nu vid X −167,152. Efteråt ska
1,509 m vid spetsen räcka även för sväng. Utvärdera framsteg separat
från geometriskt matchade bilder.

**M4** `/home/ran/src/rust/cathedralbevy/src/city/sluice.rs` ersätter `build_old_sluice_face` vid
`named_old_sluice` kant 2. Bevara övriga kanter och dörr 730.
`/home/ran/src/rust/cathedralbevy/src/city/coswald.rs` bygger egna verkstadsvolymer med `build`,
inga generella husundantag. Låt `build_fixtures` fortsätta bygga
`coswald_crane`. Gå igenom mark, regnytor, sikt och eventuell dubbel
inredning med vardera ägaren före aktivering. Se M4-specarna.

M4A får ta bort hela gamla fronten och de vanliga fönstren på kant 2.
M2 ansluter `sluice::rain_surface` med samma typer som hos Gaunt och
`pub(super)`, högsta verkliga ytan, `None` utanför. Diagonal 7150–400
har endast 0,263 m vid (−188,246 / −405,738). Bevara marken. Mät både
grafkantens passage och kroppens verkliga svep vid hörnet. Skilj äldre
brist från nytillkommet hinder. M4B håller sig inom gårdspolygonen, lämnar
den mindre simytan orörd, skyddar 22–294, 08/05, kranhjulets utstick X
238,20 och skydd vid nod 24.

**M4B** enligt `4981827`. M2 deklarerar `pub(crate) mod coswald` och
anropar `coswald::build(commands, meshes, mesh_assets, materials, plan,
collision_world)` en gång efter fixturerna i `build_named_details`.
A–D håller nya öppningar och volymer inom de egna gränserna. Behåll
genomgången 3,60 × 3,20 m vid Betriss (239,75 / 85,75). Följ båda
22-stegsloppen till Y 3,96, kropp 4,862, med minst 2,50 m huvudrum.
Vid `coswald::rain_surface` är högsta yta tegel över A och skiffer över
B/C, `None` i öppningar och utanför, även över D. Pröva båda våningar,
takfötter, D:s vridna stöd, Nolls väg och tornets synlighet. Y06 stannar
redan mellan 05 och 08. Gå även grafen 22–23–24–606. Verkliga steg,
fötter, låga räcken och stöd ger preliminärt cirka 78 m² före marginal
och celler. Lås verklig union, kontrollera öppna förbindelser och äldre
sparningar med en **egen** senare bakning efter par 29–30.

## Väder och handlingar på skilda nivåer

* M2 förmedlar genom `city`. Aktivera bara tillsammans med verklig geometri.
  Ta bort den gamla Bellfoot-rektangeln på Y 8,20 först när även portikens
  kvarvarande tak ingår. `walking_levels::rain_surface` endast för X > 0
  i Bellfoot-etappen. X < 0 först med Gradine. Prova Y på varje steg,
  nos, brokant, undersida, öppet schakt och båda sidor av fönsterindraget.
* `PrecipitationOcclusionMap::sample` behöver verklig XZ vid smala ytor,
  även efter 2 m-rastret. För Gaunt gäller sten 3,58 vid östvalv, tegel
  13,13 under indraget, trä 3,55–3,75 västerut. Skiffer Z 3,25–4,60 ger
  Y 3,72–4,08, Z 4,60–8,40 ger 6,10–6,50 och Z 8,40–20,75 ger 4,08–3,72.
  Ferrants tegel har företräde där taket är högre, med utsprång 0,55 på
  kant 1 och 0,32 på gavlarna 0/2. (−165,54 / −5,50) är fortfarande öppet.
  Prova östhuvudet på Z −5,70, västsidan på Z 25,55 och skiffer vid
  (−158,40 / 20,75) fritt från takkant. Högsta verkliga ytan vinner på skarv. `Some((0.72, Open))` återställer
  verklig himmel i Gaunts luckor, även när en granncell säger tak.
  `None` utanför lämnar övriga ytor ifred. Respektera högre verkliga tak,
  befintlig markväta och brödmarkisens exakta fåll. Undvik att grova
  cellträffar vinner över exakt geometri.
* Sätt `sheltered_listener` efter material, falskt för `Open`. Prova lyssnare
  på båda sidor om `impact_y - 0.15`, kropp och kamera vid samma XZ ovan
  och under bron. Regn ska slå på tak eller däck och genom verkliga hål.
  Spelarens besked i simmen kräver egen kontroll av höjd. `Shelter::contains`
  ser bara XZ. Kontrollera `cover_label`, takdropp, 18 skyddsplatser i
  Bellfoot, #100 i portiken och köp vid Wickmarket. Inga nya NPC-mål uppe.
* `hands_meet` tillämpar 2,50 m när `layer_node` känns igen. Testa också
  öppen trappa med två personer inom 4 m men med ett däck mellan sig.
  Föremål, grepp, handel, dörrhandtag, bevittnande, väggkrita och eskort
  får inte passera solida plan. Pröva motfall genom fri luft. Hörsel och
  sikt är olika villkor. Behåll marktrafik och logiska möten också när
  spelaren kan se ned på samma XZ.

### Bellfoot · kritans räckvidd

På 6f7ed5a gav en verklig C-hållning på tvärgången (37,50 / 5,102 / −167,00)
ett streck på väggen nere. Q21 saknade spelarens märke. Q22 sparade ett
`well_tally` på `Bellfoot Passage` och Q23 visade det på väggen. Q24–Q25
utgick från samma omärkta kopia på marken vid Y 0,902 och gav ett giltigt
streck. Det finns bara ett ankare där, vid (35,875 / 0,91 / −167,125).
Tvärgången ger 1,630 m i plan men 4,498 m i rymden. Den äldre sökningen
blev åtkomlig till fots direkt ovanför målet när gången kom till.

Behåll `entries_within` för planurvalet. I `chalkable_anchors` gäller samma
2 m i rymden för erbjudandet och för handlingen, även om en beställning
blivit gammal mellan dem. Sudda har redan samma räckvidd. Spara befintliga
märken med samma id, ankare, hand och streck. Verifiera med privat omläsning,
ett lågt steg, precis på gränsen, strax utanför och ett nåbart mål på höjd.
Kontrollera även 68, 642 och hemmets 2223. Mät var kritan ritas i ett eget
prov. Räckvidden flyttar varken fästpunkten eller bilden på väggen.

## Markexport och provbakning

1. Jämför verkliga `solid_footprints_in_band` från samma `build_city`.
   Bandet 0,01–1,81 är inklusivt. Boxar kommer först och därefter prismor
   i registreringsordning. Bevara samtliga punkter och deras ordning vid
   oförändrad mark. För Bellfoot är det 1 848, med väggar 326–327,
   stolpar 328–329 och tio steg 330–339 i nollbaserad följd.
2. Gradine isolerat förväntas ge 1 905. Lägg 57 boxar före gamla 340.
   I −X, 23 stängda steg från −10 till −17,36, Z 154,30–156,70.
   I +Z, 14 stängda steg från 154,14 till 158,62, X −42,20…−39,80,
   övriga ligger högre. Djup 0,32. Två 0,15 m breda sidostycken inom
   bredden per stegpar 1–2, 3–4, 5–6, 7–8 och 9–10 för vardera trappan.
   Union 28,416 m². 290 + 170 gamla gångbara cellcentra inom rektanglarna
   före erosion. Skilj dessa prognoser från faktisk kartdiff.
3. I Gaunts isolerade prov ska endast den avtalade framtill frigjorda
   ytan på 8,305 m² ändras. Räkna med 13 ersättningsprismor varav tio i
   gångbandet. 33 ytterligare projektioner från galler, kärra och spel
   ska helt rymmas i redan täckta socklar. Jämför först XZ-union och
   symmetrisk differens, sedan celler och verkliga strålar på rätt höjd.
   Verifiera hörnceller och kroppssvep.
   Aktivera `city::gaunt::tests::baked_route_through_both_mouths` tillsammans
   med den nya kartan. Skilj modulens geometri från slutlig nåbarhet.
4. Använd efter samråd en särskild export till privat utdata, aldrig de
   manuella tester som skriver tillgångar. I varje separat kopia av samma
   revision prova först orörd kontrollbakning. Kör sedan hela kedjan med
   `uv` via tjänsten. Skripten utgår från sin egen rot, så även skripten
   ska finnas i den privata kopian. Ordningen efter export är
   `/home/ran/src/rust/cathedralbevy/scripts/bake_navigation.py`,
   `/home/ran/src/rust/cathedralbevy/scripts/bake_places.py` och
   `/home/ran/src/rust/cathedralbevy/scripts/bake_homes.py`.
   Jämför före/efter i `/home/ran/src/rust/cathedralbevy/assets/world`. Kontrollera 0,25 m-celler,
   radie 0,35, sammanhängande yta och katedralgång, gatubredder, alla
   raka länkar, omvägar, adresser och ruttpunkter. Kräv ägare för varje
   differens. Den gemensamma celländringen ska vara exakt unionen av
   de två separata med samma riktning per bit. Avvikande grafindex,
   dörrbyte, ändrad bostad eller nytillkommet avskuret område stoppar
   bakningen för granskning. Upprepa och jämför byte för byte.
5. Basen har 10 169 noder, 10 215 kanter, 1 101 dörrar, 70 platser,
   23 namngivna områdespunkter, 29 skydd, 413 hem, 2 664 grupper av
   ståplatser och 159 skyddspunkter. Jämför hela innehållet, inklusive
   dörrkant, närmaste nod, plats, väntposition och förekommande resmål.
   Bekräfta `graph_matches_bitset`, `roads_are_walkable_end_to_end`,
   `every_named_place_is_reachable`, `every_door_is_reachable`,
   `slow::no_walkable_cell_is_solid`, `the_cut_collides_exactly_the_riser_and_the_bollards`
   och `the_door_you_see_is_the_door_you_walk_to`.

## Sparningar, gång och återkoppling

Kontrollera format 8 och `geometry_fingerprint` (M0 1941529049057589207)
enligt `/home/ran/src/rust/cathedralbevy/crates/cathedral-sim/src/checkpoint.rs`. Jämför i ordning
nodernas XZ, platsernas namn/noder, dörrarnas hus/noder, invånarfältens
ID och platsantal, antal skyddspunkter, rumsnodernas Y, trösklar, möbel-ID,
områden och skydd. Fingeravtrycket lämnar bland annat rutnät, grafkanter,
dörrkant och verklig kollisionsvolym utanför. Även en accepterad laddning
kan därför lämna en kropp inne i en ny solid.

* Ladda endast kopior av egna privata M0-sparningar vid start och i spel.
  Prova P03_1, P04_1 vid gamla stoppet, P06_1 på trappa, P07 uppe,
  T04/T05/T06/T07 vid service, V04 på nock och V05 i flyg. G16_1
  (−14,597 / 155,50) och G17_1 (−41 / 156,897) står mitt i de planerade
  stenfötterna. Ta även en privat sparning med pågående delväg genom ytan.
  Kontrollera höjd, markkontakt, fortsatt gång, NPC, hund, grepp, eskort,
  mål och kvarvarande väg. Spara efteråt på, under och utanför varje nivå
  och spela vidare efter både varm och kall laddning.
* Vid `omb_f0405` hamnar M0:s V04 på nocken och V05 i luften
  vid (205,5996 / −253,036) i den höjda formen, cirka 10,95 → 14,03 m.
  Pröva fri höjd och stöd på samma XZ vid återläsning. Bevara gång eller
  flyg, blick och säkra närlägen. Jämför kropp, öga, sim och fortsatt
  rörelse efter omedelbar omsparning och ny laddning. Gör inga breda
  korrigeringar av vardagliga sparlägen. Vid markändring måste även den
  nåbara sidan, andra kroppar och kvarvarande delväg bedömas separat.
* Vid intrång måste en avtalad säker korrigering behålla nåbar sida och
  mål eller så omarbetas geometrin. Ändrade index kräver särskilt
  migreringsbeslut. Behåll `Checkpoint::verify`, `RestoreError::Geometry`
  och levande stad vid nekad laddning. Ändra aldrig ett sparhuvud.
  Återprova `a_save_of_another_version_or_city_or_with_a_body_nowhere_is_refused`,
  `a_save_in_the_service_doorway_walks_on_identically` och
  `the_shipped_city_round_trips_through_a_save_slot_unchanged`.
* Gå med 120 Hz, kropp ±(0,35 / 0,90 / 0,35), marginal 0,002 och högst
  0,22 m uppsteg. Prova längs, tvärs, stopp, diagonal, 8/12 m/s,
  vändning, hopp, nedsteg, handledare, skarvar och öppen reservväg.
  Upprepa befintlig utvecklartrappa, båda vägarna till jämförelserummet
  och `the_public_way_is_longer_than_the_hoist`. Kontrollera faktisk
  strålträff på räcke, mellan spjälor och mot klockan, även i rörelse.
* Testa `named_cover_probes_and_open_square_are_classified`,
  `the_shipped_highmarket_walks_in_under_real_rain_and_trades_again`,
  `square_sees_the_lit_bell_at_rest_and_at_all_nine_muted_contacts` och
  `batched_city_keeps_render_entity_count_bounded`. Redovisa också
  trianglar, batcher, solider, bildtider och poppning i rörelse.
  Se `/home/ran/src/rust/cathedralbevy/features/vertikalitet/KORNING.md`. Ingen statusflytt på
  grundval av enbart byggbar kod eller lokala enhetsprov.

### Första provet av M1B

`vertikalitet-20261219-16-bellprov` på `3cf9134` gav 27 av 29 godkända.
Hela stadens export, dörrar, gånglinjer, sidoretur, sikt och regnytor
klarade kontrollen. Den verkliga regnskuren i #100 gav 4 och 10 i skydd,
inbjudan vid brödet och fortsatt handel, samma negativa fall i portiken
som i den tidigare milstolpen. Det separata positiva provet måste också
fungera. Två rättningar är inlagda. Omprov återstår.

* M1B har 11 478 trianglar och 254 solider inklusive väggar. Det lokala
  kravet är under 250 solider. Därför återstår även den avbrutna
  kontrollen av de 14 avtrycken inne i modulen. `3cf260f`, här `5487809`,
  delar tre handledare i 19 delar vardera med överlapp vid skarvarna.
  Väntat utfall 248. Kontrollera även strålarna mellan stolparna.
* M2 rättar i `cd569c8` antagandet om regn vid (36 / −161) och (32 / −167).
  Båda har öppen himmel. De verkliga skydden vid (33 / −167) och
  (33 / −171) ligger utanför den sociala portiken. Prova inbjudan,
  nekad dubbel inbjudan och återställd gest efter uppehåll som tidigare.
  Behåll samma personer, regler och ordning i provet.

### Bellfoot · verifierad deletapp 2026-12-20

**Vald version**

`82d1af7bced5f891aa9371a3fd97d05ceff5bee0` återtar
enbart ljusförsöket `50ea2a6`. Hela trädet är identiskt med `e0c3cbf`.
Det nya bygget −55r gav samma program byte för byte som −49r,
SHA-256 `040128f25ea76dc96bde078a6ed8a9dd5197a4d3e8eb66c350abfbf4cb4a9748`.
Ingen ombakning. Gradine och dess regnytor är fortsatt avstängda.

**Samlad acceptans**

På `82d1af7` gav `vertikalitet-20261220-56r-bellfoot-acceptans`
2 613 godkända ordinarie prov och inga provfel. Cargo gav 0. Jobbet
gav 1 när den privata loggläsaren missade 82 svar med mellanliggande
simuleringsloggar. −56k knöt varje namn till ett enda utfall på rätt
mål, stämde av alla målsummor och avvisade 14 skadade exempel. Först
därefter körde −56s enbart `slow::`. Alla 36 godkändes. Totalt 2 649
unika godkända prov. De nio manuella undantagen kördes aldrig.
Fall per mål, tider, källor och undantag finns i
`/home/ran/tmp/cathedralbevy/underlag/evidence/m2/rapporter/56r-acceptans.md`.
−49r gav 46 godkända riktade prov. −50r till −52r visar den valda
spelversionen i rörelse. −53r och −54r avser det separata ljusförsöket
och jämförelsen med −49r. De äldre bildserierna före avbrottet är
delvis återfunna. Bevara deras koppling till den då körda versionen.

**Gång och bärning**

Båda huvudlinjerna X 40,50 och X 41,40 fungerar
uppåt och nedåt. I −51r gick BA och BB från mark via båda övre nivåerna
tillbaka till mark utan flyg. Kroppens Y var 0,902 / 5,102 / 9,612.
Återanvänd `city::walking_levels::tests::movement::` och
`city::tests::the_cut_collides_exactly_the_riser_and_the_bollards`.
Alla 1 848 markavtryck stämmer i ordning, även 326–339. Trappan med
murarna håller gränsen med 248 solider och 10 746 trianglar. Lyktan
tillför 68 trianglar i befintliga material. Hela staden i −49r hade
2 310 entiteter med geometri, 2 114 189 trianglar i de unika modellerna
samt 2 319 solider.

**Regn och anspråk**

De två öppna och två täckta lägena från första
provet stämmer nu. Kontrollera `bellfoot_rain_distinguishes_the_porch_the_walk_and_the_light_slot`
och `bellfoot_waiters_share_the_real_rain_surface_and_the_eighteen_slot_indices`.
De 18 platserna behåller index, ägare och tidsvillkor över omläsning.
Vid en fortsatt skur får olämpliga lägen ett lokalt omval. Kontrollera
`rain_replaces_only_bad_claims_and_a_saved_clear_interval_expires_on_time`
och `simultaneous_claims_stay_apart_and_the_full_roof_has_no_node_fallback`.

* I −37 nådde alla 18 skyddet efter omläsning. I −52r hade Z206
  17 anspråk och ingen framme. Det klarnade. I Z208 var anspråken
  släppta men sju personer var kvar i gångarna. Z209 var tom. En ny
  skur gav 18 anspråk och 11 anlända vid Z216. Minsta avstånd mellan
  mål var 1,261 m. Minsta marginal till öppet vid lodrätt regn var
  0,470 m vid de avlästa ankomsterna. Se `/home/ran/tmp/cathedralbevy/underlag/evidence/m2/rapporter/52r-tak.tsv`.
* Skilj de 13 återläsningarnas motorsteg från senare bilder. I T105 var
  två gående 0,155 m från varandra vid steg 26. Första närliggande
  sparpunkten i −37 är från steg 28 och mäter 0,297 m. I T109 stod två
  personer 0,403 m isär. V29_1 visade två par fötter från sidan. Båda
  fortsatte. Vid korgen i V44–45 i −38 kom Tobin ut med Corin bakom.
* I −52r gick spelaren tre turer in och ut på X 37,50. I Z212 var
  Gude Tarn 0,503 m från spelaren på samma höjd. Bara sparning finns
  där. Orsaken till den första kortare returen är okänd. Nästa tur gick
  hela vägen in. Vid olika höjd räcker ett avstånd i XZ inte för att
  påvisa ett kroppsmöte.

**Inbjudan och dagsljus**

Marknadsprovet för #100 gav inträde vid
Wickmarket och tio i skydd vid Bellfoot. För den positiva kontrollen
i portiken används `the_two_real_roofs_share_one_invitation_until_a_dry_spell`
och faktisk gång. I −37 In3–5 syns Segwins gest vid (38,56 / −159),
inträdet och återblicken. I −45 gav T106 och T115 inbjudan vid Z −157,50
respektive −159. T117 hade värden utanför bild. Jämför verkliga armlägen,
till exempel F15 i −39, F14 i −42 och F13 i −45. Gestflaggan kan vara
kvar medan handen sänks.

Två oberoende läsare såg bättre kontakt i entrén med högst 410 000 lumen
och inre halvvinkel 0,40 rad (`5e23680`). Armen och ansiktets riktning är
lättare att följa. En masklik skugga, namn över handen och otydlig gest
i vissa vinklar kvarstår. Vid klart väder och på natten är entréns
dagsljus släckt. −47 hade fler långsamma rutor än föregående omgång.
Sex hela regnfönster om 15 s i −47 och −52r vid samma ljusnivå gav
629 respektive 622 rutor, median 116,40 respektive 116,10 ms och
p95 284,53 respektive 214,62 ms under 40 %-taket. Spridningen tillåter
ingen säker slutsats om den enskilda ljuskällans kostnad.

**Natt och vägval**

I −50r föredrog två läsare tänd lykta från båda
håll. P87 uppför visar tre steg. I P88 nedför syns två kanter innan
övergången försvinner. Räcket kan uppfattas som stängt. U16:s bild
visar rörelse medan sparningen redan ligger vid räcket. U17 är ett
avsiktligt stopp. I −54r gick spelaren ned och runt hörnet i P94–P97
med båda ljuskäglorna. Två andra läsare fick ett något tydligare första
fotfäste med 2,24 m, men ingen hittade ut på planet tidigare. Den runda
ljuskanten blev skarpare. Behåll 2,20 m med halvvinklarna 0,34 och
0,42 rad. Planet och den äldre entrétröskeln är ännu svåra att urskilja
i nattregn. Från gatan såg vi inget bart glas eller spill under balken.
Den blå ytan i P25 är absidens äldre mosaik. Se
`/home/ran/tmp/cathedralbevy/underlag/evidence/m2/rapporter/54r-nattkant.md`.

**Namn och handling**

Namn döljs när de nya däcken eller träreturens
steg verkligen skymmer. Äldre visning genom mur eller sten kan kvarstå.
D79 (0°/+15°) visar ett namn vid bildens nederkant och D82
(106,37°/−82,22°) ett namn över bröstningen utan erbjudande genom
steget. Q89–90 visar järnbandet i räcket. Vaktdörren ligger bakom
till höger. I BB0 i −51r syntes ett erbjudande till p0067 över gatsten.
Personen var nära i båda intilliggande sparningar. I W24–25 gick det
att sudda strecket medan handerbjudandet gällde någon bakom kameran.
Vid V44–45 gjordes ingen överlämning. Behåll ordinarie fokus. Kontrollera
`bellfoot_chalk_offer_and_action_agree_across_the_walk_and_leave_old_marks_alone`
och `bellfoot_hands_cannot_trade_through_either_walk_and_can_meet_on_one_level`.
