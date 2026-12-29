Status: 2026-12-29 · **plan, väntar på ja.** Delarna är skrivna och räknade på `vertical/t10-murfot-55`. Inget är ritat, byggt eller sett i spelet.

# M15 · Vid murens fot, norr och öster

Gatan innanför stadsmuren är 30 till 34 m bred från mur till hus, och inget händer i den (bild, 1160). Till bygge 55 blir den en gata igen
på norra sidan från z 200 och på hela östra sidan. Wickmarket gör söder, väster och nordvästra hörnet på samma sätt.

**Greppet:** mellan gatans mitt och muren går ingen. Den remsan, 12 till 24 m, får stängsel ända ut till gatukanten, och bakom dem står det som folk
har där. Loren har ordningen: en gata som hålls öppen för vakt, lagningskärror, brand och dynghämtning, som får smalna vid fattiga lotter och
verkstäder men aldrig försvinna (`lore/places/03_new_places_and_infrastructure.md:104-109`).

## Platserna

Grunden är **läst** (står i loren), **följer** (dras ur den) eller **gissad**.

| | Plats | Det man minns | Vem och varför | Grund |
|---:|---|---|---|---|
| 1 | **Murarnas lagningsplats,** (347; 163) till (350; 134) | En halv strävpelare med valvbågen av färskt virke kvar, och stenar sorterade i storlek. **Framför den gamla lagningen i muren är marken bar,** och ingen ställer något där | Muren lagas för stadskistans pengar. Gile Toll, gammal murarmästare, bor vid hörnet | följer; var bräschen låg säger loren inte |
| 2 | **Hjulmakarens rad,** (347; −29) till (346; −49) | Vagnshjul lutade mot muren, från störst till minst, och en vagn på bockar med ena axeln bar | Lise Tarn, 18, börjar sin dag just här. Körarna från Stone Gate kommer med hjulen | följer |
| 3 | **Krukmakarnas ugn,** (345; −63) till (344; −92) | En rund tegelugn med sotig mun, tegelpannor och krus på tork, och en hög av spruckna skärvor mot muren | Fyra krukmakare bor intill. Havise Skell bestämmer vem som bränner och när | ugnen läst, platsen följer |
| 4 | **Milisens övningsplats,** (341; −159) till (339; −193) | Bar trampad mark framför tanners tavlor på muren, sex pålar, och ett långt ställ med spjut där **tre krokar är tomma** | Alla femton i milisen bor här. Rohese Bram letar efter tre spjutspetsar | följer |
| 5 | **De krossade klockformarna,** (159; −471) till (135; −471) | Stora skal av bränd lera, böjda som klockans axlar, med bokstäverna spegelvända på insidan | En gjuten klocka får sin form sönderslagen. Klockgjutarna håller till 100 m bort | följer |
| 6 | **Trädgården i fyra steg,** (−60; −467) till (−126; −466) | Fyra smala lotter nedför backen, var och en med sitt stängsel, och en svinstia i vinkeln mot tornet | Idonea Marle, 71, lantarbeterska, bor intill. Clemence Pell, 80, har svin nästan enligt sitt tillstånd | lotterna lästa, stian följer |
| 7 | **Flodens gamla portar,** (−147; −465) till (−180; −465) | Två väldiga slussluckor av ek lutade mot muren, och tvätt på linor mellan dem och stolparna | Luckorna togs ut när The Cut fylldes. Lise Pike tvättar åt andra och bor bakom | följer |

**Två mindre:** *brandskjulet* i nordöstra hörnet (260; −423), med sju meter långa stegar och krokar under tak, och *gaturensarnas gård* vid Harne Gate
(81; −470) till (60; −469), tre låga fack där halm, aska och gatuslam hålls isär.

**Mellan dem, av de gemensamma delarna:** tre trappor mot murgången (en med en tom, städad sovplats under), fyra strävpelare, ett halmskjul med täppa, ett
fähus med hage, virke, och bagarnas ris vid Harne Gate.

## Vad kameran ser i de värsta fallen (1160)

| Bilds plats | Kamera | Blir |
|---:|---|---|
| 3 | `kv-O-07` | svinstian och tornet först, sedan lott 3 och 4 nedför backen |
| 4 | `kv-O-03` | klockformarna på 15 till 35 m, fähuset bakom tornet |
| 5 | `kv-N-07` | ugnen och torkskjulet på 15 till 45 m |
| 6 | `kv-O-08` | tvätten över marken, portarna mot muren bakom den |
| 10 | `kv-N-08` | strävpelaren och trappan på 10 till 45 m, övningsplatsen bakom |

Nummer 1 och 8 är wickmarkets. `kv-OM-02` ser rakt in mot tallys nya kyrkogård i 54, så där väntar jag på bilden av 54 innan jag lägger till något.

## Räknat

* **Inga krockar:** 0 av 49 ytor kommer närmare än 1,2 m från gångnätets linjer, 1,5 m från en dörr, 0,6 m från en plats där någon står, eller in i ett hus eller
  torn. Räknat mot båda städernas nät.
* **Längsta tomma sträcka längs muren blir 27 m.** Regeln är högst 60.
* **Vagnarna** från Stone Gate svänger av vid (331; 118) och kommer inte in på någon av ytorna.
* **Marken** är nästan plan tvärs över gatan, 1 m på 25. Längs med faller den sex meter mellan Harne Gate och slusshuset, och där går trädgården i steg.
* **Farten:** tio sträckor på 25 till 70 m. Tak: 15 000 trianglar nära och 1 000 på håll per sträcka. Den enkla formen tar över på 95 m, och spelaren har
  högst tre sträckor nära på en gång. Mäts med `CATHEDRAL_NO_FRONTS=NAMN`.

## Så görs det

* **Delarna:** `scripts/tally/wallfoot.py`. **Platserna:** `scripts/tally/wallfoot_north.py`. Provbiten med alla delar: `wallfoot_proof.py`, som inte är med i spelet.
* **I spelet:** en rad per sträcka i `YARDS` i `src/city/fronts.rs`. Ingen ny materialsort.
* **Hindren** är `thing` i `assets/places/wall_*.tsv` och kräver en bakning. Listan över ytor med mått: `/home/ran/tmp/cathedralbevy/underlag/evidence/murfot/platser55.py`.
* **Det som inte görs:** inget altare och ingen skylt vid bräschen, inga namn på kyrkor eller torn, ingen öppen dörr genom muren, inget öppet vatten, inga högre hus, inga
  nya personer.
