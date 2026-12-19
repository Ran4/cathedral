Status: Köad 2026-12-19 · ⟨par 31⟩ · sektion och avstämning före kod.

# M4A · När den långa gatan tar slut

Studera `/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/the_sluice/the_sluice_001.png`.
Högt, utskjutande murverk pressar ihop gatan. Strimmor av ljus i djupa
öppningar, vertikala lyftspår och ett lågt sidovalv leder blicken åt olika
håll. S01 → S01_1 i `/tmp/cathedral-vertical-20261219-smRFIY/dev/day01`
kommer 20,47 m närmare. Ändå förblir slutet två svarta plana rektanglar
under raka balkar med vanliga fönster intill.

**Leverans.** Forma om mötet mellan Cut och porthuset i verklig sektion.
Få valv, indragen tyngd, lagad sten, slitet torrt galler, spår av en borttagen
lyftanordning och den högre väktardelen att höra ihop. Låt det vidsträckta
stråket ta slut mot djup skugga. Låt ögat i stället hitta den gångbara
sidovägen mot Harne när man kommer nära och vänder. Visa vad som bär över
huvudet och hur den fyllda bädden möter muren vid fötterna. Välj själv
form och djup efter prövning framifrån och snett. Behåll torr stad, Colms
små spår och Alders hemlighet. Ingen ny mekanik.

**Gräns.** Äg `named_old_sluice`, enbart kant 2 från (−188,50, −406)
till (−238,50, −406), s 0–50, Y 0–12,50 och egna anslutningar till
befintlig takfot. De två nuvarande fälten är 16 × 6,20 m vid X −226,50
och −200,50. Förlägg djupa smygar inåt med tät rygg. Ersätt de gamla
fronter som M2 tar bort. Övriga kanter, tak, grannhus, Cut, trottoarer,
sonderingar och markkontur förblir hos värden. Nod 8 står endast 0,375 m
framför muren vid X −213,375. Prova kropp med marginal 0,352 m per axel
och frilägg även böjen. Inga nya markhinder utan separat beslut.

Läs `/home/ran/src/rust/cathedralbevy/lore/places/02_canonical_gazetteer.md` och
`/home/ran/src/rust/cathedralbevy/lore/places/04_routes_and_sightlines.md` ihop med nätet.
Textens gångvalv och dagens solida kvarter skiljer sig. Skydda den verkliga
omvägen vid 398–400 längs sidan till 403 och dörr 730 på kant 0.
Låt en öppning som ser genomgående ut leda till fri väg. Kräver förslaget
en ny passage genom huset, redovisa den separat till M2 före ingrepp.
Behåll råttornas torgpunkt vid (−213,50, −400).

**Ägare och anrop.** Samma ägare från analys till verifierat resultat har denna
spec, `/home/ran/src/rust/cathedralbevy/src/city/sluice.rs` och egen undermapp med tester.
M2 anropar följande bara på rätt hus, och `build` en gång i `build_named_details`
i stället för `build_old_sluice_face`. Endast `wall_cuts` får en separat
väggkopia efter filtrering. Ange exakta snitt och höjdsolider före kod.

```rust
pub(super) fn adapt_openings(building: &Building, openings: &mut [Vec<FacadeOpening>]) -> ()
pub(super) fn wall_cuts(building: &Building, cuts: &mut [Vec<FacadeOpening>]) -> ()
pub(super) fn build(commands: &mut Commands, city_meshes: &CityMeshes,
    meshes: &mut Assets<Mesh>, materials: &CityMaterials, plan: &CityPlan,
    collision_world: &mut CollisionWorld) -> ()
```

**Prov.** S01 start (−213,50, −368), blick 0°/+6°, normal ögonhöjd.
Fortsätt till vändningen på marken och gå tillbaka. Kontrollera sikt från
långaxeln, valvets undersida, läsbara öppningar utan HUD, tät skarv med
vägg och tak, regn vid kant, trafik, kollision och kostnad. Låt en annan
granskare pröva S02 (−195, −380), 30°/+8°, och en ny sidogång från
dörrsidan i lågt ljus. M2 äger anrop, export, helstad, väder och tjänstejobb.
Redovisa avvikelser och rätta efter bildjämförelsen. Lämna slutsträckorna fria.
