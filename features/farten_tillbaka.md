Status: 2026-12-25 · Uppmätt i natt, och orsaken till den största delen är visad i bygge 44: de egna materialen på gator, väggar och tak. Rättningarna är skrivna till bygge 45 men varken byggda eller mätta.

# Farten tillbaka: 43 ritar omkring 2 ms långsammare än 38

Natten till 2026-12-25 mättes 36 till 43 på samma platser, 189 varv. En bildruta på Wickmarket klockan 12 med 1 000 extra
invånare har gått från 10,0 ms (38) till 12,6 (43). Målet är att komma tillbaka utan att något ser sämre ut.

**Allt mättes med en webbläsare på grafikkortet,** 15–20 % av en tråd, lika för alla byggen. Skillnaderna är flera gånger större än
spridningen, men gränserna döms först när en mätning gjorts utan den.

## Vad varje bygge kostar

| | 36 | 38 | 39 | 40 | 41 | 42 | 43 |
|---|---|---|---|---|---|---|---|
| Wickmarket (−17,4; 262), ms | 10,1 | 10,0 | 11,5 | 12,0 | 12,0 | 12,3 | 12,6 |
| The Cut (−166), ms | 9,5 | 9,7 | 11,1 | 11,3 | 11,3 | 11,8 | 12,2 |

* **39 är den största delen,** +1,2 till +1,5 ms överallt, också inne i katedralen där ingen gata syns. Allt kom med `39a`.
* 37 kostade 0,75 till 1,0 på fem av sju platser. 43 kostar 0,2 till 0,4 också där inget är ändrat.
* Den platta staden följer den klättrande. Tända lyktor kostar inget extra. De nya figurerna är snabbare än de gamla.
* Långhuset fullt av folk på Bellday kostar 2 ms mot en vanlig dag. Gränsen var 4.
* Starten: kall 4,7 → 6,6 s, varm 3,2 → 4,2 s, från 36 till 43.

## Var tiden går

* **Inte bildpunkterna:** skillnaden är lika stor i 640 × 360.
* **Inte skuggorna, mer än till en del:** 1,3 av 1,4 ms finns kvar på Wickmarket utan dem.
* **Inte huvudtråden:** utan folk är den lika snabb i 43 som i 34. Den väntar på renderaren.
* **Kvar är renderarens arbete på processorn.** Mest misstänkt: stadens egna materialsorter (`ExtendedMaterial` med egen
  `MaterialPlugin`, utan `#[bindless]`). De var 2 i 35, 4 i 36–38, 6 i 39–42 och 7 i 43. Bygge 41 lade inte till någon och kostade
  nästan inget. Det är ett samband, inte ett bevis: slussen blev inte dyrare i 37, och 40 kostade 0,3 utan ny sort.
* **Skuggorna är ändå den största enskilda posten:** 2 ms på Wickmarket, och omkring 5 av 14 ms inne i långhuset, där solens
  skuggor ritar staden utanför.

## Ordning

1. **Prov av orsaken: visad.** `CATHEDRAL_PLAIN_MATERIALS=1` lägger stadens vanliga material på gator, väggar, tak, hällar och gräs.
   Samma program, fyra varv av varje: Wickmarket 12,4 → 11,2 ms, The Cut 11,8 → 10,9, långhuset 14,3 → 13,0. Det mesta kostar för
   att materialen används, inte för att sorterna är registrerade.
2. **Rättningen, skriven till 45:** en gemensam bindgrupp per sort och hälften så många material. Målet är talen ovan med
   oförändrat utseende. Den räcker troligen inte ända till 38.
3. **Långhuset, skrivet till 45:** solens och lampornas skuggor ritar inte det som ingen ser inifrån.
4. **Starten.**
5. Simuleringens toppar över 12 ms står i [jamnare_bildrutor.md](jamnare_bildrutor.md).

**Tills orsaken är känd: inga nya materialsorter.** En ny plats använder dem som finns.

## Klart när

* Wickmarket och The Cut ligger högst 0,5 ms över 38 med 1 000 extra invånare, i båda städerna, mätt utan annan last.
* Långhuset tomt klockan 12 ligger högst 0,5 ms över 37.
* Kontaktkartorna före och efter ser likadana ut.

Siffrorna: `underlag/evidence/integr/plan/natt-2026-12-25/*.tsv`, sammanfattade i leverans 739.
