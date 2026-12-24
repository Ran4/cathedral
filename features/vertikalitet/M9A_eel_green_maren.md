Status: ARBETAR 2026-12-24 · gren `vertical/t10-maren` · Saint Marens kyrka och kyrkogård först, därefter Maren's Green. **Eel Bridge ingår inte längre**, den tas senare. Inget är byggt än.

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
| Långhus | X −147,7 till −133,3, Z −237,4 till −275 | takfot 5,3 m, nock 13,6 m |
| Södra armen, gaveln mot torget | gavel vid X −174,55, Z −269,4 till −255,5 | takfot 5,0 m, nock 13,3 m |
| Norra armen med porten över regnskyddet | gavel vid X −107,4, porten vid (−118, −257) | takfot 5,0 m |
| Kor | Z −275 till −297,6 | takfot 4,6 m, nock 10,8 m |
| Klockstapel | (−140,5, −275,6), klockan på ljudets höjd | 3,4 m bred, korset vid 23 m |
| Stiglucka | vid muren, Z −271,4 | skiffertak på fyra stolpar |
| Benhus | sin gamla plan | raserad mur mot torget med dörr, lykta, skiffertavla och kvast |

* **Dörr 731** sitter i gaveln på sin gamla plats. Den som går in försvinner i ett 1,7 m djupt mörker bakom dörrbladet, så dörren måste ha en vägg runt sig.
* **Muren** är 0,7 m hög med järnstaket. Spelaren kan gå in genom stigluckan, och ingen annan går dit.
* **Solider:** båda husen räknas som urholkade i `src/city/carved.rs`. Det som står utanför planen ställs dit efter att gångnätet är räknat, som i `ilvane::stand`.
* **Kod:** `src/city/maren.rs` och `src/city/maren/`. Stenen är Ilvanes och teglet är Coswalds, så inga nya stora texturer behövs.

## Steg 2 · Maren's Green

Fiskröken, torkställningarna, de utkragade husen till vänster, den täckta bron med trappan, den öppna ladan och varorna. Stånden står där de står. Planeras när steg 1 är levererat.

## Vad som skulle fälla det

* Något fast under 2,5 m som stänger en gånglinje eller en plats där någon står, i någon av städerna.
* Klockan man ser och ljudet på olika platser.
* Mer än 0,2 ms per bildruta på platsen.
* Pölar som speglar sig ljusblå. De ska vara få och mörka.
