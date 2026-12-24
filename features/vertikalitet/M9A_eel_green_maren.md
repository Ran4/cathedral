Status: 2026-12-24 · Saint Marens kyrka, kyrkogård och benhus finns i develop (42) och är sedda i spelet. Eel Bridge är skriven till bygge 43 (`vertical/t10-alder`) och står i [M6B](M6B_tanners_alder.md). Kvar: Maren's Green och fartmätning.

# M9A · Saint Marens kyrka, sedan Maren's Green

Specen skrevs 2026-12-19, före terrasserna, och är omskriven 2026-12-24.

**Facit**

* `lore/inspiration_images/places/saint_marens_church/saint_marens_church_001.png`
* `lore/inspiration_images/places/marens_green/marens_green_001.png`

## Vad som gäller

* **Marken.** Torget ligger på 9,0 m i den klättrande staden, kyrkans golv på 9,358 och benhusets på 9,433. Marken stiger åt nordväst till 10,1 m vid kyrkans västra hörn. I den platta staden är allt 0.
* **Fryst:** båda husens grundplan, dörr 670 (benhuset, kant 1) och 731 (kyrkan, kant 9), noderna 386, 480, 524, 525 och 527, ståplatser, stånd, processionens väg och M7A:s sikt längs X −215 från Z −169 till −269.
* **Klockan hördes inte där den syntes.** Tornet stod vid (−158,5, −285,6), men Maren Smallvoice ringer från (−140,5, 17, −275,6). Ljudets plats ligger kvar och klockan flyttas dit.
* **Regnskyddet `saint_marens_porch`** (tio platser vid nod 386) hade inget tak i spelet.

## Steg 1 · Kyrkan och kyrkogården

Grundplanen är 45 × 62 m, för stor för en låg sockenkyrka. Därför står en mindre korskyrka i den, och kyrkogårdens mur följer den frysta linjen. Gångnätet går redan runt den, så ingen går genom gravarna.

| Del | Plats | Mått |
|---|---|---|
| Långhus | X −147,7 till −133,3, Z −236,6 till −275 | takfot 5,3 m, nock 13,6 m |
| Södra armen, gaveln mot torget | gavel vid X −175,5, Z −269,4 till −254,6 | takfot 5,0 m, nock 13,4 m |
| Norra armen med taket över regnskyddet | gavel vid X −106,5, taket vid (−115,5, −254) | takfot 5,0 m, nock 11,7 m |
| Kor | Z −275 till −298,6 | takfot 4,6 m, nock 10,9 m |
| Klockstapel | (−140,5, −275,6), klockan på ljudets höjd | 3,4 m bred, korset vid 23 m |
| Stiglucka | X −176, Z −271,75 | skiffertak på fyra stolpar |
| Kyrkogård | allt inom de gamla väggarna som inte är kyrka | 84 gravar, mur 0,46 m, järnstaket till 1,2 m |
| Benhus | sin gamla plan | raserad mur av natursten mot torget, upp till 8,2 m, med dörr, lykta, skiffertavla och kvast |

* **Dörr 731** sitter i gaveln på sin gamla plats. Den som går in försvinner i ett 1,7 m djupt mörker bakom dörrbladet, så dörren måste ha en vägg runt sig.
* **Väggarna går ut till grundplanens linje** där de möter gatan. I den klättrande staden slutar gatan där, och jorden under husen ligger en dryg meter lägre.
* **Klockan svänger** med slagen när hon ringer för de döda (`bell knell` i drive).
* **Kyrkogården** kan spelaren gå in på genom stigluckan. **Känd begränsning:** ingen annan kan gå dit förrän gångvägarna räknas om, så en vakt som följer efter blir stående vid muren.
* **Solider:** kyrkan räknas som urholkad i `src/city/carved.rs`. Grindens och förstukvistens stolpar står utanför planen och ställs dit efter att gångnätet är räknat, som i `ilvane::stand`.
* **Två gallerier** som låg osynliga inne i det gamla huset byggs inte längre.
* **Regnet** faller på kyrkogården och inte på dem som står vid norra porten eller i stigluckan (`src/weather/cover.rs`, leverans 625 och 635). Ändras kyrkans rutor, porten eller grinden måste samma tal ändras där.
* **Kod:** `src/city/maren.rs` och `src/city/maren/`. Stenen är Ilvanes och teglet stadens, så inga nya texturer behövs.

## Steg 2 · Maren's Green

Fiskröken, torkställningarna, de utkragade husen till vänster, den öppna ladan och varorna. Stånden står där de står. Den täckta bron med trappan är Eel Bridge och byggs i [M6B](M6B_tanners_alder.md).

## Vad som skulle fälla det

* Något fast under 2,5 m som stänger en gånglinje eller en plats där någon står, i någon av städerna.
* Klockan man ser och ljudet på olika platser.
* Mer än 0,2 ms per bildruta på platsen.
* Pölar som speglar sig ljusblå. De ska vara få och mörka.