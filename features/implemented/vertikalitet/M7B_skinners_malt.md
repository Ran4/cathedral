Status: 2026-12-31 · **Klar i develop** sedan 49, sedd i spelet i båda städerna och mätt. Ljuset mot kölnan, takets undersida, glöden och skinnen i korgarna är rättade i 50.

# M7B · Genom Malt Passage till Skinners' Court

Loren: `lore/inspiration_images/places/skinners_court/skinners_court_001.png`. En mörk infart under tak ramar in en trång, våt
arbetsgård: tvätt på lina, trappa med lyft och hink, loftgångar, en täckt gång högt upp och kyrkan ovanför. Den blir spegelvänd här,
för från mälteriet ligger kyrkan åt höger.

Malt Passage har ingen egen bild. Texten säger: under mälteriet, låg, varmt korn, säckar i lyft, och en sväng som är för trång
för vagnar.

## Vad som gäller och vad som är överspelat

Utkastet från 2026-12-19, med siktmått och två förslag, finns i historiken (`git show 8ef601a:features/implemented/vertikalitet/M7B_skinners_malt.md`).
Det skrevs innan staden fick terrasser.

* **Gäller:** mälteriets hus, dess gavel mot Fabric Way med kranen och dess lyktor är orörda. Kärrans väg genom gården i den
  platta staden är fri. Ingen siktlinje går genom rosen, och inget bekräftar ryktet om strålen.
* **Överspelat:** M2:s kö och gränsprov, valet mellan "logesidan" och "lastsidan", samt taket på 15,6 m.
* **Nytt:** farten. Inga nya materialsorter, högst 0,2 ms, enkel form på håll (`features/implemented/farten_tillbaka.md`).

## Marken

| Plats (X; Z) | Platt | Klättrande |
|---|---|---|
| Malt Passage, östra änden (166; 117) | 0 | 17,8 |
| Infarten till gården (134,6; 121) | 0 | 19,0 |
| Gårdens mitt (124; 122) | 0 | 19,8 |
| Tornet (120,5; 106) | 0 | 20,6 |
| Nod 473, där skinnberedarna har sin post (108,1; 122,1) | 0 | 20,8 |

* I den klättrande staden faller gården 1,8 m från väster till infarten, och bakom den står terrassmurarna. Mälteriets golv
  ligger på 19,09.
* Varje del bär sin egen plats. Loftet, hörnhuset, gången, trappan och tornet lyfts tillsammans, eftersom de sitter ihop. Bord,
  baljor och korgar lyfts var för sig, och hällarna följer marken hörn för hörn.
* Det som står på marken går 1,7 m ner under sitt golv.

## Formen

Allt står i `scripts/skinners/court.py`. Husen i planen är orörda.

| Del | Mått |
|---|---|
| Torkloftet i norr | X 121,2–131,2, vridet 14° så att fronten syns från infarten. Stenstolpar, loftgång på 4,0 m, takfot 9,4, nock 12,4 |
| Hörnhuset | X 114,8–121,2, Z 120,5–132. Sten till 6,9 m, sedan virke och puts. Takfot 10,0, nock 13,5 |
| Stentornet i söder | X 118,4–122,6, Z 103,7–108,4. Brädhuv, nock 12,3 |
| Täckta gången mellan dem | golv 4,0, nock 7,2. Fri höjd under den 3,7 m, i den klättrande staden 3,0–3,4 |
| Trappan med lyftet | från gården upp till gången, med hinken i linan |
| Infarten | 5,25 m bred, 10 m djup, med stenväggar, sliten puts, lykta, bänk och hudar |
| Malt Passage | en lagd väg mellan stolpar med tvärbjälkar, fri höjd 2,6 m (3,2–3,8 i den klättrande staden, där marken ligger lägre än mälteriets golv), spannmålsbod, brädvägg mot kärrorna och säck i lyft |
| Kölnan | X 151,2–156,4, Z 88,9–93,3. Eldhålet vetter mot Malt Passage, och en lagd väg går dit mellan räckena, tvärs över kärrornas |
| Spännramarna | fyra, högst 2,3 m, med hela skinn: ett halvt skrapat och ett nästan vitt mot infarten, två vid gården i väster |

Grannhuset `omb_i0465` har nock 17,2. De nya husen är alltså lägre än det.

## Farten

* **63 752 trianglar.** De ersätter inget, för gården var tom.
* 22 200 trianglar ritas alltid, och 12 900 av dem kastar skugga: väggar, tak, golv och grovt virke. Resten (räcken, brädor, hudar,
  säckar, korgar, järn) ritas bara inom omkring 65 m och utan skugga. Bortom 120 m tar stadens egen regel vid (`src/city/afar.rs`).
* `CATHEDRAL_NO_SKINNERS=1` ritar inte platsen eller dess ljus, för att mäta med och utan. Kropparna och regnskydden står kvar.
* Inga nya texturer och inga nya materialsorter. Materialen är Bellstands sten, ek, tegel och järn, Wickmarkets puts och
  korgflätning, Tallys säckväv och Ilvanes hällar.
* Sju ljus utan skugga: en lykta i infarten och tre i Malt Passage (700 000 lumen var, lite under The Needles lykta), två på långa krokar över
  vägen till kölnan (950 000) och elden i kölnan (1 500 000). Med 20 000, som mälteriets tre gamla lyktor har, syns inget sken i spelet. Talen står sist i `skinners.tsv` och går att ändra
  utan ny packning.

## Räknat mot näten

`underlag/evidence/skinners/prov.py` och `rutor.py`, i båda städerna:

* Ingen av de 130 kropparna är för nära en länk, kärran, någon av invånarnas platser eller nod 473. Reglerna är de som Wickmarkets
  prov har.
* En enda gångbar ruta stängs in, 0,25 m bred, under loftet.
* **4 942 rutor (4 946 i den klättrande staden), omkring 300 m², är gångbara i dagens nät men får en kropp över sig.** Ingen väg går där. De rättas i en andra
  bakning (`features/implemented/gangvagarna_bakas_om.md`).
* **Folkets regnplatser under mälteriet:** var och en av de namngivna får en egen punkt inom 6 m från (149; 104,5), och nätet känner inte de
  nya sakerna. Därför ligger säckarna och kornet vid kölnan. Kvar är brädräcket vid Z 107: omkring två av hundra får sin punkt i det, tills
  näten är bakade igen.

## I spelet

* `src/city/skinners.rs` ställer upp allt. Varje del har en egen plats i `assets/places/skinners.tsv` och lyfts med den.
* Regnet slutar vid de fyra taken (`skinners::roof`, `src/weather/cover.rs`).
* Hällarna är Ilvanes, med samma ljus i skuggan (`ilvane::wet`). De under tak har inga pölar.
* Hindren till den andra bakningen står i `features/implemented/gangvagarna_bakas_om.md`.

## Proven

`src/city/skinners/tests.rs`. Varje prov listar alla fel på en gång, i båda städerna där höjden spelar roll, och har ett motfall:

| Prov | Vad det fångar |
|---|---|
| `the_pack_is_whole_and_every_face_looks_the_way_it_is_lit` | trasig packfil, en del utan plats, för många trianglar, för höga hus |
| `everybody_walks_and_stands_where_they_did` | något i vägen för folk, kärran, posten, invånarna eller regnplatserna |
| `a_body_finds_its_way_out_from_everywhere` | en ficka som man inte kommer ut ur |
| `nothing_low_is_only_a_picture` | något man går rakt igenom |
| `all_of_it_stands_on_the_ground_of_both_cities` | något som svävar, och hällar under gatan |
| `one_can_go_up_the_stair_to_the_loft` | ett steg som är för högt eller en vägg i vägen |
| `the_rain_ends_on_the_roofs` | regn genom taken eller torrt på gården |
| `every_light_has_its_flame` | ljus utan lykta |

## Kvar

Packfilen checkas in vid leveransen. Därefter bygge, prov, bilder i båda städerna (dag, kväll, natt och regn) och fartmätning vid infarten.
