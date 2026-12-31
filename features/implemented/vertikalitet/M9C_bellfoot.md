Status: 2026-12-31 · **Klar i develop** sedan 43 och sedd i spelet. Folk tar vägen genom gången sedan den andra bakningen (52), med egna regler för dem som väntar ut regnet där.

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
| Varorna | de två korgarna och lådan står kvar på sina ställen. Ett smalt bord med fem korgar längs muren mellan valvet och lådan, 34 cm djupt, X 35,15–35,49, Z −172,30 till −169,95. Plankor i hörnet vid tornet |
| Giles läger | halm och filt under trappan, mot norra muren vid mynningen, (39,2; −165,4) |
| Dörren i tornets vägg | samma plats som förut, nu med planklås, bom och stenram |

Från gården ser man också en list med järntrissa och rep, som i loren. Lamporna hänger där de hängde. Inga nya ljus. Formen görs i `scripts/bellstand/porch.py` och ligger i samma fil som tornet,
`assets/places/bellstand.bin`. Den växer från 62 260 till 93 570 trianglar, och skuggan från 56 768 till 74 591. **Farten är
inte mätt.** Gränsen är 0,2 ms.

Uppmätt mot loren på kvällen, av 255: golvet i skugga 47 mot 51, putsen 48 mot 44.

## Gjort i Rust

* **`src/city/mod.rs`, `build_bellfoot_passage`:** bygger bara trappan, mynningen och ljusen. Resten kommer ur packen.
* **Kollisionsexporten:** `bell_square::tests::before_the_arch` sätter tillbaka de två hela murarna på plats 326 och 327 i
  listan och tar bort det som står där nu. Den går efter Tallys, för dess två stånd ligger tidigare i listan.
  `export_collision_footprints` är orörd: **nästa bakning får med öppningarna**, som orkestratorn beslutat.
* **`walking_levels/tests.rs`, `bell_geometry`:** gångproven går mot de riktiga murarna.
* **Kritan (`src/city/marks.rs`, `OPENED`):** från platsens nod når ingen av de åtta strålarna en vägg längre. Märket söks från
  (35,875; −164,25) och hamnar på muren mellan mynningen och valvet, X 35,15.
* **Gile (`round/hangman.rs`, `BED`):** sover på (39,2; −165,4), 3,75 m från noden och 4 m från valvet. Förut lottades platsen
  ur namnet och blev (36,04; −167,60), mitt för valvet. Den som stoppar Gile på vägen hindrar inte att Gile går hela
  vägen till sängen.
* **Virket (`bell_square::boards`, `pillory.rs`):** trappans bjälkar och straffstocken har plattformens ek, med ådringen längs
  virket. Förut var de enfärgade.

## Prov

| Prov | Motfall som måste falla |
|---|---|
| Spelaren går från mynningen ut på torget genom valvet, och från gården genom båda öppningarna | samma väg med hela murar |
| Allt fast under 2,5 m ligger i de gamla murarna, utom bordet och plankorna, och ingen gångbar ruta är i en kropp | ett bord som är 0,65 m djupt |
| Kritmärket ligger på en vägg, 6 mm framför den, och inte bakom putsen | leta från nod 562 |
| Gile har en väg till sängen i båda näten, sover mer än 2 m från båda öppningarna, och går dit även från 2 m håll | platsens nod |
| Ljuset över den låga muren: från gångens mitt är himlen fri mellan murens krön och trappan | en mur upp till trappan |
| Valvringen över mynningen mot Bell Way går in bakom båda stolparna och står ut 3 cm från väggen | ringen lika tjock som på broarna |
| Regnet når inte in under taket, och de aderton platserna är lika torra som förut | proven från M1B, oförändrade |

Räknat i Python på förhandsmodellen: vägarna är fria, 0 gångbara rutor ligger i en kropp i båda näten, och närmaste regnplats
är 0,65 m från en kropp.

## Kvar som det är

* **Korgarna och lådan stoppar inte spelaren.** Rutorna under dem är gångbara i näten, så en kropp där vore fel tills de bakas om.
* I regn kan någon ställa sig innanför valvet. Ingen av de aderton platserna ligger i själva öppningen.

## När näten bakas om

1. **Folk ska gå genom båda öppningarna.** Länka nod 562 ut genom valvet vid (34,8; −167,0) till gatan utanför, och
   genom öppningen vid (40,3; −169,56) till gården norr om trappan.
2. Ta bort hjälparen som sätter tillbaka de hela murarna.
3. Ge korgarna och lådan kollision.
4. Pröva regnplatserna, Giles läger och eskorternas väg igen, eftersom fler går genom gången.
