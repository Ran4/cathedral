Status: Köad 2026-12-19 · ⟨par 31⟩ · sektion och avstämning före kod.

# M4B · Stenhuggarnas arbetsgård

Se `/home/ran/src/rust/cathedralbevy/lore/inspiration_images/places/coswalds_yard/coswalds_yard_001.png`.
Ett hugget block och en lyftlina nära kroppen leder upp i en öppen
arbetsvåning, en hög gavel och ställningar. Bakom allt syns katedralen i en
ljus kil. I Y01–Y03 i `/tmp/cathedral-vertical-20261219-smRFIY/dev/day01`
finns redan lyft och arbete. Mellan enstaka stenupplag, ett stort ljust
ämne och utspridda stånd dominerar plan öppen mark och låga avlägsna hus.

**Leverans.** Forma arbetsgårdens kanter på djupet och höjden. Gör det
möjligt att uppleva en följd av stora och små arbetsrum på vägen mellan
öppet lass, skyddad huggning och ritgolv. Visa vad som bär upp arbetet och
vad som hanteras under tak. Låt hjul, hissat block, ställningar och
takresning ge olika kontur när man passerar. Det ska gå att se hur
lasten kommer in och vidare, var man kan stå i skydd och varifrån
torntoppen återkommer. Låt markens slitage, stenflis och trösklar följa
användningen. Välj omfattning efter riktiga vyer. Inga nya personer,
arbetsmoment i simuleringen, kanaler eller allmänna butikssystem.

**Gräns.** Äg nya egna verkstadsvolymer, deras väggar, tak, öppningar och
gårdsytor innanför `coswalds_yard`. Utgå från kant 0 (181,50, 78,40) →
(262, 75,60) in mot upplag 04 och kant 3 (249,40, 142,10) → (194,80,
139,30) in mot ritgolvets bortre sida. Lås verkliga intervall på plats.
Kranens sida kan användas upp till kant 1 inom polygonen. Behåll
anslutningarna öppna. Inga fasader på grannhus, lodge eller malthus.
Läs `/home/ran/src/rust/cathedralbevy/lore/places/02_canonical_gazetteer.md` och
`/home/ran/src/rust/cathedralbevy/lore/places/04_routes_and_sightlines.md`.

* Fabric Way är 7 m bred via (252, 101,50) → (223,50, 108,50) → (168, 72).
  Prova lång last i svängen, även från Stone Gate. Skydda befintlig fri
  bredd och höjd, noder 22/23/24, 606, vagnar, sikt till tornets ställning
  från logen och försvinnande/återkomst vid nästa krök.
* `coswald_crane` (244,50, 99,40) har 8 × 8 m planmärke. Mät verkligt svep
  med roterad ram, hjulradie 1,84, linor, arbetare och last i båda lägen.
  Behåll `coswald_tracing` 32 × 21 m runt (225,60, 117,60), veckans
  kapitäl på `coswald_fixture_03` (244,355, 115,520), övriga stackar,
  stånd inklusive 08, kunder och fåglar. Redovisa behövliga byten av
  befintliga fält till M2 före kod. Inga dubbla tak eller dolda passager.

**Ägare och anrop.** Samma ägare från analys till verifierat resultat har denna
spec, `/home/ran/src/rust/cathedralbevy/src/city/coswald.rs` och egen undermapp med tester.
M2 anropar `coswald::build` en gång i `build_named_details` med den riktiga
planen. Kranen och befintliga aktiviteter byggs fortfarande av värden.

```rust
pub(super) fn build(commands: &mut Commands, city_meshes: &CityMeshes,
    meshes: &mut Assets<Mesh>, materials: &CityMaterials, plan: &CityPlan,
    collision_world: &mut CollisionWorld) -> ()
```

Ange egna avtryck, ytor över huvudet och behov av regnskydd separat.
Nya markhinder eller byte av befintlig modell kräver avtal med M2 och egen
senare kontroll av navigeringen. Ingen ändring av par 29–30:s bakning.

**Prov.** Y01 (216, 110), −71°/+8° och Y02 i morgonserien. Y05 i
`/tmp/cathedral-vertical-20261219-smRFIY/dev/narrow01`. Följ lastvägen i båda
riktningarna i ögonhöjd. Gå in mot arbetet och titta ned och upp, med
rörlig och vilande kran. Kontrollera fötter, höjd, stöd, väta, skugga,
materialbatcher, sikt och kostnad. Låt annan granskare använda Y03 i morgonserien, Y04 i
`/tmp/cathedral-vertical-20261219-smRFIY/dev/noon01` och en egen passage från sidan.
M2 äger anrop, export, helstad, väder och tjänstejobb. Rätta fynd efter
bildjämförelsen. Lämna slutsträckorna fria.
