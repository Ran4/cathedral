Status: ARBETAR 2026-12-24 · ⟨par 31⟩ · gren vertical/t10-coswald, från develop 717bb64. Ersätter den gamla modulen på vertical/m4b-coswald, som aldrig byggdes in.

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
(207,8; 118,3). Gaveln, 13,5 m, går därifrån mot (196,1; 111,5) och långsidan mot (198,8; 133,9). Från ritgolvets
nordöstra hörn (234,8; 112,4) blir utsnittet bildens: verkstadens hörn 5° till vänster om mitten, gaveln till 9° höger och
Lanthorns norra torn 19° till höger.

| Del | Mått |
|---|---|
| Verkstaden | 13,5 × 18 m, bjälklag 3,5 m, takfot 7,4 m, nock 12,6 m |
| Ställningarna | bakom bortre långsidan och bakre gaveln, 15–16,5 m |
| Handkranen | fot (227,5; 113,9), arm över upplag 01 |
| Bänken med rosetten, kärran, kalkgropen | på var sin fri plats, minst 0,5 m från varje gångfil |

* Bottenvåningen är öppen. Återvändslinjen går genom mittfacket i gaveln och ut genom första facket i bortre långsidan.
* Trampkranen, kapitälen, stånden och ritgolvet är stadens egna och rörs inte. Upplagens släta lådor får ett skal av
  riktiga block.
* Marken får lera, flis och pölar där arbetet pågår.

## Krav

* Varje gånglinje i båda näten är fri för en kropp i hela sin längd, och genomfarterna i hela sin bredd. Post 24 med 5,9 m
  runt om, ståndens köpare och trampkranens svep är orörda.
* Allt fast under 2,5 m har kollision. Spelaren kan gå in under loftet från alla öppna fack och ut igen, och det finns
  ingen ficka att fastna i.
* Högst 0,2 ms mer per bildruta. Skugga bara från stomme, tak och sten.
* Regn faller inte genom taket.

## Prov

`city::coswald::tests` håller måtten ovan i båda städerna, med ett motfall för gånglinjerna. Bilder tas i ögonhöjd från
Stone Gate, ritgolvet, Fabric Way, logen, Draper's Reach och inne under loftet, dag och kväll, i båda städerna.
