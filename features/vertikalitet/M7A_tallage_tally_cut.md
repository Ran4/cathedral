Status: ARBETE PÅGÅR 2026-12-24 på vertical/t10-tally (roll tally). Inget byggt och inget sett i spelet än.

# M7A · Tally Bridge och Tallage

Facit är två bilder: `lore/inspiration_images/places/the_tally_bridge/the_tally_bridge_001.png` och
`lore/inspiration_images/places/the_tallage/the_tallage_001.png`. Den som står på torget vid vågen och ser mot bron, åt
+Z, ska känna igen båda: två stora rundvalv på en grov pelare, en bebodd korsvirkesvåning med tegeltak ovanpå, ett
stentorn till vänster och magasinet med svalgångar och hissarm till höger. The Cut i övrigt hör inte hit.

## Specen mot koden i dag

**Gäller:** bron är `named_tally_bridge`, X −244 till −183 och Z 66,5 till 80,5, och möter magasinet vid X −232,5 och
tullhuset vid X −193. Gatan går igenom på långsidorna, 39,5 m bred. Pantbanken, hissen på framsidan, Lise Copps disk,
vågens gång och vägen runt kvarteret rörs inte.

**Överspelat:** bildmapparna under /tmp, filnamnen `tallage_front.rs`, `tally_span.rs` och `cut_frontages.rs`, kravet på M2
och ny bakning. Näten och tabellerna är frysta. En lång kartläggning av platsen, gjord 2026-12-19 före terrasserna,
ligger i `/home/ran/tmp/cathedralbevy/underlag/evidence/v7a/M7A_tallage_tally_cut.md`. Måtten på vågen, stånden och
vagnen i den stämmer fortfarande.

**Marken:** hela torget och marken under bron ligger plant på 13,00 m i den klättrande staden, på centimetern. Samma
modell passar i båda städerna. Magasinets golv är 0,68 m lägre och tullhusets 0,69 m högre än torget.

**Varför bron är en låda i dag:** stadens brokod letar efter valven på kortsidorna, och de ligger inne i grannhusen.

## Var pelaren får stå

Ingen pelare får plats mitt i gatan. Där går huvudlinjen (X −216,3), Lantern Roads vagn vänder under bron på Lowmarket
(ut till X −206,1) och skrivarna har sin plats vid nod 484. Det här är fritt i båda näten:

| Del | X | Z | Varför där |
|---|---|---|---|
| Pelaren mot torget | −221,6 till −218,75 | 69,4 till 73,8 | står där stånd 01 är solitt i dag |
| Pelaren mot väster | −221,6 till −218,75 | 77,0 till 80,3 | utanför skrivarnas 5,9 m och gångfilens bredd |
| Tullens torn, två murar | −205,0 till −198,7 | 67,0 till 70,3 och 76,95 till 80,4 | tvärvägen 484–486 är fri i hela sin bredd (3,3 m åt var sida) |

* Mellan pelarens två delar är ett tvärvalv. Mellan tornets två murar är en öppen hall, där tullens disk och bänk redan
  har sina platser i alibigåtan, (−193,6; 75,9) och (−194,5; 78,5).
* Gången längs tullhuset, X −198,7 till −193, går igenom tornet och är fri som förut.
* **Stånd 01 försvinner.** Det är en skyltbod utan försäljare. Stånd 07 står inne i tornets nordvästra hörn och byts mot
  en lucka i muren. Båda är kvar i planen och i tabellerna.
* Gatlyktan vid (−219,75; 68,75) står kvar och hamnar mitt framför pelaren.

## Vad som byggs

1. **Bron.** Två valv, 10,5 och 11,9 m breda, hjässa 9,3 m. Dubbla ringar, kontreforer och kapitäl, vapensköldar,
   en list, och ovanpå den en korsvirkesvåning med luckor på glänt, folkets fönster och ett läktarräcke mot torget.
   Tegeltak med två skorstenar.
2. **Tullens torn** vid valvets vänstra sida, 2,4 m framför bron: sten, en utkragad korsvirkesvåning överst, eget tak.
3. **Magasinets framsida** intill bron: två svalgångar på knän och ett hisshus med arm och en hängande bal. Allt över
   huvudhöjd.
4. **Vågen** på torget: grova stolpar, två bommar, kedjor, vikter och motviktens stenpelare runt den rörliga delen.
5. **Vågboden** med sitt lilla skiffertak och skrivarna i luckan.
6. **Varorna:** balar, säckar, krukor, korgar och kistor runt vågen, utanför alla gånglinjer, och oxparet.
7. **Gårdstrappans tak** i pantbanken, där man slår i huvudet på väg ner. Kräver att gåtans väg prövas igen.

Ordningen är 1–3, 4–5, 6, 7. Varje del kan levereras för sig.

## Krav

* Varje gånglinje i båda näten är fri i hela sin bredd, liksom vagnens väg och vändning, invånarplatserna och 5,9 m
  runt nod 479, 484 och 486.
* Allt fast under 2,5 m har kollision. Man kan gå under bron från alla håll och ut igen.
* Proven i `city::tallage` gäller oförändrade: folkets väg, hissen, sikten och hörseln.
* När det regnar söker folk skydd under bron, upp till 9 m från dess mitt. Ingen får hamna i stenen.
* Högst 0,2 ms mer per bildruta framför bron och på torget.

Formen görs i `scripts/tally` och packas i `assets/places/tally.bin`. `src/city/tally.rs` läser den.
