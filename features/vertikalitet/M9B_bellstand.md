Status: 2026-12-24 · Första omgången finns i develop (41) och är sedd i spelet. Den mörkare klockan kom i 42 och Bellfoot-gången i 43 (M9C). Kvar: fartmätning. Ersätter förstudien från 2026-12-19.

# M9B · Bellstand, klocktornet och utroparens torg

Facit: `lore/inspiration_images/places/the_bellstand/the_bellstand_001.png`. Den som kommer in på torget ska känna igen
bilden: ett smalt, högt torn av ljus, sliten sten med den stora klockan synlig högst upp, en plattform av grovt timmer
framför, en mur full av kungörelser till höger och en täckt gång på en stor stenbåge till vänster.

## Specen mot koden i dag

**Gäller:** torget är plant i båda städerna (21,0 m i den klättrande), The Scold ringer på riktigt, plattformen,
straffstocken, utroparens plats, Bellfoots gång och trappa, och dörrnoden 656.

**Överspelat:** förbudet mot att röra tornet. Tornet är nu huvudsaken. Bildmapparna under /tmp finns inte längre.

**Det som styr formen:** tornets grund i planen är 22 × 25 m, och den är fryst. Gångvägarna går 0,4 m från västväggen.
Därför är tornet ett smalt torn i grundens nordvästra hörn, och resten av grunden är en låg vaktgård.

## Platsen

| Del | Var och hur stor |
|---|---|
| Tornet | mitt (40,4; −183,4), 13 m brett vid foten och 10 m vid klockan, takfot 33,7 m, spets 48,3 m |
| Klockrummet | golv 24,0 m, valv mot torget 4,8 m brett, öppet åt alla fyra håll |
| The Scold | axeln (36,4; 29,55; −183,4). Samma höjd som förut, 2,6 m längre in |
| Vaktgården | X 34,9–55,8 Z −201,5 till −190,3, och en gavel mot norr vid X 46,5–55,8 |
| Stenbågen med den täckta gången | från vaktgårdens hörn (34,9; −201,5) till huset `omb_i0217` (27,6; −212,1), 5,7 m fri höjd i mitten |
| Kungörelsemuren | västra väggen i Bellfoots port, X 34,4 |
| Plattformen | planens plats, 13 × 8 m. Däck 0,8 m och en upphöjd plats för utroparen 1,9 m |
| Loftgångarna | på `omb_i0217`, `omb_f0213`, `omb_f0200` och `omb_f0197`, cirka 6 m upp |

* **Husen är lika höga som förut.** Användaren har sagt nej till fler våningar. Torget sluts av det som hänger över det:
  den täckta gången och loftgångarna.
* **Inget sticker ut under 2,5 m.** Strävpelarna får sitt djup av att väggen dras in mellan dem. Bågen bärs av de två
  husen och rör inte marken.
* **Hönan** (`missing_hen`) har kvar sitt hörn på plattformen. Trappsteg leder från torget upp till utroparens plats.
* **Inget folk i gången eller fönstren**, som loren har. Inga personer får läggas till.
* Tornets sten är en egen textur. Muren har Gaunts grova sten, taken skiffer från Lanthorn och tegel från Coswalds gård.

Formen görs i `scripts/bellstand` (se dess README) och ligger packad i `assets/places/bellstand.bin`.
`src/city/bell_square.rs` läser den.

## Varifrån tornet syns

Räknat från gångnätets noder med en höjdkarta över husen och katedralen.

* **Från Gradine och Wickmarket syns det inte alls.** Lanthorn står i vägen, vilken höjd tornet än har.
* **Södra gränden är platsens stora fjärrvy.** Klockan syns i gatans mitt på 144 m, och längst bort på 233 m.
* Spetsen syns från 148 noder i den platta staden och 128 i den klättrande. Dagens torn syns från 50 och 47.

## Krav

* Inget som stoppar en kropp står utanför tornets eller plattformens gamla plan, så ingen får mindre plats än förut.
* Spelaren kan gå in mellan strävpelarna och ut igen. Det finns ingen ficka att fastna i.
* Ett lass på 3,0 m går under bågen där Harne Road går, i båda städerna.
* Klockan rör varken sten eller timmer i hela sin gungning. Den syns från torget i vila och i alla nio slag, som förut.
* Utroparens plattform kan gås upp på från torget i båda städerna. Torget ligger 4 cm under tornets golv i den klättrande.
* Där väggarna är indragna ligger slitna stenplattor. Gatan har ett hål för hela grunden, och i den klättrande staden
  ligger jorden en meter ner. Där bär plattorna också den som går, med en låda per ruta i `stand`.
* Dörren vid nod 656 är stadens egen, med samma blad som i de andra husen.
* Klockan hörs därifrån den syns.
* Högst 0,2 ms mer per bildruta än i dag. **Inte mätt.** Nätet har 62 260 trianglar, varav 56 768 i skuggan.

Proven ligger i `src/city/bell_square/tests.rs` och `src/city/scold/tests.rs`.

## Vid nästa bakning av näten

Tornets rad i `carved::CARVED` och `before_the_crier` kan tas bort när näten har bakats om med platsens egna kroppar.
