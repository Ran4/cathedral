Status: FÖRHANDSMODELLEN KLAR 2026-12-24 · gren vertical/t10-bellfoot. Ingen Rustkod ännu. Den skrivs när spelbilderna av Bellstand är godkända. Till 42 eller 43.

# M9C · Bellfoot-gången, vägen under trappan till torget

Facit: `lore/inspiration_images/places/bellfoot_passage/bellfoot_passage_001.png`, och `lore/places/04_routes_and_sightlines.md`
("Bellstand reveal"): gången ramar in det ljusa torget och utroparens plattform, med trappan snett över.

**Felet före ombyggnaden:** gången var en återvändsgränd. Den går längs trappan, slutar i tornets vägg och var stängd mot
torget av muren med kungörelser. Själva trappan är klar sedan M1B och rörs inte.

## Beslutat av orkestratorn 2026-12-24 (leverans 641)

1. **Spelaren får gå genom öppningar som folk inte använder.** Näten är frysta. **Folk tar vägen när näten bakas om nästa
   gång**, se sista avsnittet.
2. **Muren med kungörelser får kortas.** Papperen flyttas till det som är kvar och till gångens insida.
3. **Stenvalv mot torget och en öppning mellan trappans stolpar** åt andra hållet. Inte ett stenvalv där också: ljuset över
   den låga muren ska vara kvar.
4. **Kritmärkets nya vägg ska ha ett eget prov.**
5. **Gile får inte bli stående i valvet eller i väggen.**

Oförändrat från M1B: trappan, dess mått och räcken, bandet under 3,15 m, regnskyddet och de aderton platserna. Loren säger
att platsen inte döljer något. Därför finns ingen lucka, inget tecken och ingen mörk nisch.

## Platsen

| Del | Var och hur stor |
|---|---|
| Valvet mot torget | södra muren, X 34,45–35,15, Z −169,1 till −164,9. 4,2 m brett, anfang 1,85 m, 2,85 m högt i mitten |
| Öppningen mellan stolparna | norra muren, X 39,95–40,65, Z −171,26 till −167,86. 3,4 m bred, ekbjälke på 2,46 m |
| Muren mot torget | sten som förut, 28 papper på de 7,4 m närmast tornet och vid mynningen |
| Insidan | flagnande puts över grov sten, 88 små papper (37 till på sidan mot gården), brunt brädtak på bjälkar, småsten packad med torr jord, inget vatten |
| Varorna | de två korgarna och lådan står kvar på sina ställen. Bänk längs norra muren, plankor i hörnet vid tornet |
| Giles läger | halm och filt under trappan, mot norra muren vid mynningen, (39,2; −165,4) |
| Dörren i tornets vägg | samma plats som förut, nu med planklås, bom och stenram |

Från gården ser man också en list med järntrissa och rep, som i loren. Lamporna hänger där de hängde. Inga nya ljus. Formen görs i `scripts/bellstand/porch.py` och ligger i samma fil som tornet,
`assets/places/bellstand.bin`. Den växer från 62 260 till 92 099 trianglar, och skuggan från 56 768 till 73 939. **Farten är
inte mätt.** Gränsen är 0,2 ms.

Uppmätt mot loren på kvällen, av 255: golvet i skugga 47 mot 51, putsen 48 mot 44.

## Att göra i Rust

* **`src/city/mod.rs`, `build_bellfoot_passage`:** ta bort golvet, murarna, brädtaket, dörren, papperen, lyktornas nät, korgarna
  och lådan. Behåll ljusen och `walking_levels::bellfoot`. Murarnas kroppar kommer ur packen.
* **Kollisionsexporten:** en hjälpare i provet sätter tillbaka de två hela murarna på samma plats i ordningen (326 och 327),
  och tar bort bänken och plankorna. Den ska kräva att murarna är öppna bara i de två öppningarna. Samma hjälpare i
  `export_collision_footprints`, annars öppnar nästa export gången av misstag.
* **`bell_square/tests.rs`:** gränsen på 90 000 trianglar höjs, och `nothing_low_stands_outside_the_old_plan` får känna till de två
  murarna, bänken och plankorna.
* **`walking_levels/tests.rs`, `bell_geometry`:** bygger hela murar ur `PORCH`. Gångproven ska gå mot de riktiga kropparna.
* **Kritan (`src/city/marks.rs`):** från platsens nod 562 når ingen av de åtta strålarna en vägg längre. Platsen får en egen
  punkt att leta från, (35,875; −164,25). Då hamnar märket på muren mellan mynningen och valvet, X 35,15.
* **Gile (`crates/cathedral-sim/src/round/hangman.rs`):** hans sovplats lottas ur hans namn och blir (36,04; −167,60), mitt för
  valvet. Han får en fast plats, (39,2; −165,4), 3,75 m från noden och 4 m från valvet.

## Prov som ska finnas

| Prov | Motfall som måste falla |
|---|---|
| Spelaren går från mynningen ut på torget genom valvet, och från gården genom båda öppningarna | samma väg med hela murar |
| Allt fast under 2,5 m ligger i de gamla murarna, utom bänken och plankorna, och ingen gångbar ruta är i en kropp | en bänk 0,3 m längre ut |
| Kritmärket ligger på en vägg, 6 mm framför den, och inte bakom putsen | leta från nod 562 |
| Gile sover minst 1 m från båda öppningarna och 0,35 m från varje kropp, i båda näten | den lottade platsen |
| Ljuset över den låga muren: från gångens mitt är himlen fri mellan murens krön och trappan | en mur upp till trappan |
| Regnet når inte in under taket, och de aderton platserna är lika torra som förut | – |

Räknat i Python på förhandsmodellen: vägarna är fria, 0 gångbara rutor ligger i en kropp i båda näten, och närmaste regnplats
är 0,60 m från en kropp.

## Kvar som det är

* **Korgarna och lådan stoppar inte spelaren.** Rutorna under dem är gångbara i näten, så en kropp där vore fel tills de bakas om.
* I regn kan någon ställa sig innanför valvet. Ingen av de aderton platserna ligger i själva öppningen.

## När näten bakas om

1. **Folk ska gå genom båda öppningarna.** Länka nod 562 ut genom valvet vid (34,8; −167,0) till gatan utanför, och
   genom öppningen vid (40,3; −169,56) till gården norr om trappan.
2. Ta bort hjälparen som sätter tillbaka de hela murarna.
3. Ge korgarna och lådan kollision.
4. Pröva regnplatserna, Giles läger och eskorternas väg igen, eftersom fler går genom gången.
