Status: ANDRA OMGÅNGEN LEVERERAD FÖR BYGGE 2026-12-24 · gren vertical/t10-coswald. Första omgången är byggd, sedd i spelet och med i 37. Den andra är räknad och läst, inte byggd. Ersätter den gamla modulen på vertical/m4b-coswald, som aldrig byggdes in.

# M4B · Coswalds gård, stenhuggarnas arbetsplats

Facit: `lore/inspiration_images/places/coswalds_yard/coswalds_yard_001.png`. Den som kommer in på gården ska känna igen
bilden: en stor öppen verkstad i två våningar av grovt timmer, med tegeltak, brädgavel och ställningar bakom, en handkran
med talja och ett hugget block nära kroppen, bänken med rosettstenen, kärran med ljusa block, kalkgropen, stenflis och
pölar, och katedralen i en ljus kil till höger.

## Specen mot koden i dag (2026-12-24)

**Gäller:** gårdens polygon, Fabric Way 7 m genom (252; 101,5) → (223,5; 108,5) → (168; 72), trampkranen, ritgolvet,
veckans kapitäl på upplag 03, stånden 06–09, inga nya personer eller arbetsmoment.

**Överspelat:** bildmapparna under /tmp, `coswald::build` med den gamla signaturen, verkstaden vid X 234–250 Z 80–92 (den
stod till höger om katedralen, spegelvänt mot bilden) och kravet på ny bakning. Näten är frysta.

**Marken:** gården är plan på 15,50 m i den klättrande staden, på centimetern när, från X 184 till 250 och Z 80 till 138.
Först vid X 182 och Z 141 börjar den luta. Samma modell passar alltså i båda städerna.

**Den klättrande stadens nät har fler linjer över gården:** 606 → 3251, (216; 108) → 3183, (180; 131) → 3183,
(256; 101) → 3033 och en återvändslinje (213; 116) → (192; 114) som bara fångar upp den som står utanför gatorna.

## Platsen

Verkstaden står på den västra delen av gården, mellan Fabric Way och logen, där ingen gata går. Närmaste hörn är
(207,8; 118,3). Gaveln, 13,5 m, går därifrån mot (196,1; 111,5) och långsidan mot (198,8; 133,9). Lorens utsnitt fås från
(238,5; 110,4), en meter bakom bänken: verkstaden i mitten, handkranen till vänster, trallan framför och Lanthorns norra
torn i kilen till höger.

| Del | Var och hur stor |
|---|---|
| Verkstaden | 13,5 × 18 m, bjälklag 3,55 m, nock 12,7 m, hörn (207,8; 118,3) |
| Ställningarna och provfönstret | bakom bortre långsidan och bakre gaveln, upp till 17 m |
| Handkranen med taljan och blocket | fot (228,4; 114,1), armen över upplag 01 |
| Bänken med rosetten | (235,6; 112,4) |
| Trallan med ljusa block | (231,4; 111,4) |
| Den huggna parapeten | (231,9; 114,8) |
| Kalkgropen | (206,1; 109,7) |
| Stenkärran | (200,6; 107,2) |
| Halvhuggna stenar, trummor, stapel och högar | mellan handkranen och (237,5; 121,5), och en hög vid stenkärran |
| Virkesskjulet | (212,5; 83,0), norr om Fabric Way |
| Nästa fönster, ritat i full storlek | på ritgolvet vid (216,4; 122,6), utan höjd |

* Bottenvåningen är öppen. Återvändslinjen går genom mittfacket i gaveln och ut genom första facket i bortre långsidan.
* Trampkranen, kapitälen, stånden och ritgolvet är stadens egna och rörs inte. Upplagens släta lådor får ett skal av
  riktiga block.
* Marken har lera, flis, stenskrot, småblock och blöta hjulspår där arbetet pågår. Småblocken är lägre än ett trappsteg och
  stoppar ingen. Pölarna speglar himlen på dagen och nästan inget på natten. Under
  verkstadens tak är golvet jord utan vatten, för skuggljuset som en pöl speglar vet inget om tak.

Formen görs i `scripts/coswald` (se dess README) och ligger packad i `assets/places/coswald.bin`. `src/city/coswald.rs`
läser den.

## Krav

* Varje gånglinje i båda näten är fri för en kropp i hela sin längd, och genomfarterna i hela sin bredd. Post 24 med 5,9 m
  runt om, ståndens köpare och trampkranens svep är orörda.
* Allt fast under 2,5 m har kollision. Spelaren kan gå in under loftet från alla öppna fack och ut igen, och det finns
  ingen ficka att fastna i.
* Högst 0,2 ms mer per bildruta. Skugga bara från stomme, tak och sten.
* Regn faller inte genom taket.

## Vad nätet inte vet

Näten är bakade när gården var tom och är frysta. Den som går längs gatorna går fri, men den som väljer en slumpad
gångbar punkt kan gå rakt genom en ny sak. Det gjorde hunden på gården (`dog_coswald`). Den har nu sin plats i gårdens
fria hörn, (252,4; 128,5), med 8 m koppel. En gammal sparning har kvar hundens gamla plats. Vid nästa bakning ska
gårdens solider med. Då kan undantagen för gården i `no_walkable_cell_is_solid` och `before_the_work` tas bort.

## Prov

`city::coswald::tests` håller måtten ovan i båda städerna, med motfall för gånglinjerna, fickorna och kollisionen. Bilder
tas i ögonhöjd från Stone Gate, ritgolvet, Fabric Way, logen, södra sidan och inne under loftet, dag och kväll, i båda
städerna.

## Småfel rättade till 52

Skrivet 2026-12-29, inte byggt. Sett i bilderna av bygge 50.

* **Marken såg ut som konfetti.** Flisorna är färre, grå och delvis nedtrampade i mörkare lera.
* **Den huggna rosetten på bänken liknade ett bildäck.** Där ligger ett stycke masverk med två trepass, som i loren.
* **Stenskrotet är grå sten** i stället för bruna klossar, och **repen** är mörka och lindade i stället för gula ringar.
* **Himlen syntes genom loftet,** som vita streck mellan golvbräderna och en springa längs väggens fot. Båda är täta.
* **Kalken** har form i solen i stället för att vara utfrätt.

Trianglar: 156 924, förut 156 775. Hindren är oförändrade.

## Helgonet som muren behöll, till 52

Skrivet 2026-12-29 efter orkestratorns ja (1047), inte byggt.

Coswald the Wall-Wright gick in i bräschen och bad dem lägga skiften fram till honom. I tre anfall höll han den gröna
muren, och den behöll honom. Under provfönstret, på gårdens baksida, provar murarna honom i muren.

* Armarna går ner och bakåt mot stenarna, och huvudet är sänkt. **Medvetet avsteg:** loren säger "with his back and spread
  arms", men med utbredda armar läses han som ett krucifix. Orkestratorn valde de sänkta (2026-12-29).
* Muren sväller ut runt honom i fyra skift till bältet, med ett femte vid hans högra hand, som den redan har slukat.
* Han når högst 15 cm ut under 1,9 m och behöver inget eget hinder.
* **Gården har nu 159 500 trianglar av 160 000.** Allt nytt måste betalas med något annat. Undersidor som vilar på sten och
  en femtedel av nätet i masverket är borttagna för att ge plats.
