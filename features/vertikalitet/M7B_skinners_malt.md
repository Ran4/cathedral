Status: 2026-12-26 · Förhandsbild klar i båda städerna på `vertical/t10-skinners`, väntar på orkestratorns ja. Ingen spelkod är skriven. ⟨par 35⟩

# M7B · Genom Malt Passage till Skinners' Court

Loren: `lore/inspiration_images/places/skinners_court/skinners_court_001.png`. En mörk infart under tak ramar in en trång, våt
arbetsgård: tvätt på lina, trappa med lyft och hink, loftgångar, en täckt gång högt upp och kyrkan ovanför. Den blir spegelvänd här,
för från mälteriet ligger kyrkan åt höger.

Malt Passage har ingen egen bild. Texten säger: under mälteriet, låg, varmt korn, säckar i lyft, och en sväng som är för trång
för vagnar.

## Vad som gäller och vad som är överspelat

Utkastet från 2026-12-19, med siktmått och två förslag, finns i historiken (`git show 8ef601a:features/vertikalitet/M7B_skinners_malt.md`).
Det skrevs innan staden fick terrasser.

* **Gäller:** mälteriets hus, dess gavel mot Fabric Way med kranen och dess lyktor är orörda. Kärrans väg genom gården i den
  platta staden är fri. Ingen siktlinje går genom rosen, och inget bekräftar ryktet om strålen.
* **Överspelat:** M2:s kö och gränsprov, valet mellan "logesidan" och "lastsidan", samt taket på 15,6 m.
* **Nytt:** farten. Inga nya materialsorter, högst 0,2 ms, enkel form på håll (`features/farten_tillbaka.md`).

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
| Malt Passage | en lagd väg mellan stolpar med tvärbjälkar, fri höjd 2,6 m (3,2–3,8 i den klättrande staden, där marken ligger lägre än mälteriets golv), spannmålsbod, brädvägg mot kärrorna, säck i lyft och en eldstad där malten torkas |

Grannhuset `omb_i0465` har nock 17,2. De nya husen är alltså lägre än det.

## Farten

* **55 237 trianglar och 107555 hörn.** De ersätter inget, för gården var tom.
* 19 600 trianglar ritas alltid, och 13 000 av dem kastar skugga: väggar, tak, golv och grovt virke. Resten (räcken, brädor, hudar,
  säckar, korgar, järn) ritas bara inom omkring 65 m och utan skugga. Bortom 120 m tar stadens egen regel vid (`src/city/afar.rs`).
* Inga nya texturer och inga nya materialsorter. Materialen är Bellstands sten, ek, tegel och järn, Wickmarkets puts och
  korgflätning, Tallys säckväv och Ilvanes hällar.
* Sex lyktor utan skugga.

## Räknat mot näten

`underlag/evidence/skinners/prov.py` och `rutor.py`, i båda städerna:

* Ingen av de 124 kropparna är för nära en länk, kärran, någon av invånarnas platser eller nod 473. Reglerna är de som Wickmarkets
  prov har.
* Ingen gångbar ruta stängs in.
* **4 775 rutor, omkring 300 m², är gångbara i dagens nät men får en kropp över sig.** Ingen väg går där. De rättas i en andra
  bakning (`features/gangvagarna_bakas_om.md`).

## När förhandsbilden är godkänd

1. `src/city/skinners.rs` med prov i `src/city/skinners/tests.rs`. I `mod.rs` bara inkopplingen.
2. Packfilen `assets/places/skinners.bin`, med delarnas platser, checkas in först vid leveransen.
3. Prov: vägar, kärra, platser, instängning, varje del på sin mark i båda städerna, trappan går att gå uppför, regnet under taken, och
   trianglarna mot talen ovan. Varje prov får ett motfall som måste falla.
4. Kameror i båda städerna, dag, kväll, natt och regn. Farten mäts vid infarten.
