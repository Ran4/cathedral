Status: DEL 1–6 LEVERERADE TILL BYGGE 2026-12-24 på vertical/t10-tally (roll tally). Inget byggt och inget sett i spelet än. Del 7, trappans tak, levererad för sig samma dag.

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

## Var det får stå

Ingen pelare får plats mitt i gatan. Där går huvudlinjen (X −216,3), Lantern Roads vagn vänder under bron på Lowmarket
(ut till X −206,1) och skrivarna har sin plats vid nod 484. När det regnar ställer sig folk under bron. En pelare i två
delar prövades först, men då hade 21 av 413 hamnat i stenen, 18 av dem i den norra delen. Därför är det en enda pelare,
och bron är smalare än i planen: taket går från Z 68,2 till 75,2. Det här är räknat mot båda näten:

| Del | X | Z | Varför där |
|---|---|---|---|
| Pelaren | −221,3 till −217,5 | 69,5 till 73,8 | står där stånd 01 är solitt i dag |
| Tullens torn, två murar | −205,0 till −198,7 | 67,0 till 70,3 och 76,95 till 79,3 | tvärvägen 484–486 är fri i hela sin bredd |
| Vågens stolpe | −221,5 | 42,6 | den öppna marken framför magasinet, väster om gatan |
| Vågens skålar | −228,0 till −222,0 | 41,8 till 43,4 | samma |
| Vågboden | −222,3 till −218,7 | 33,4 till 36,4 | mellan gatan och vågen |

* Mellan tornets två murar är en öppen hall, där tullens disk och bänk redan har sina platser i alibigåtan,
  (−193,6; 75,9) och (−194,5; 78,5). Gången längs tullhuset går igenom tornet och är fri som förut.
* **Stånd 01 och 07 försvinner.** De är skyltbodar utan försäljare. Båda är kvar i planen och i tabellerna.
* Gatlyktan vid (−219,75; 68,75) står kvar och hamnar framför pelaren.
* **Hunden på torget** strövade 28 m och hade gått genom det nya. Nu håller den sig 9 m från (−222,6; 58,0), där inget står
  i vägen (orkestratorns beslut på leverans 578).
* **Vågen flyttar.** I planen står den mitt på gatan, på (−214,2; 45,5), och folk gick igenom dess högra stolpe. Där måste
  skålarna hänga över huvudhöjd, och då kan ingen lasta dem. På sin nya plats hänger de 0,8 m över marken. Ljudet när
  något vägs kommer från den gamla platsen, 11 m bort, och vågen svänger till det som förut.

## Vad som byggs

1. **Bron.** Två valv, 11,1 och 11,8 m breda, hjässa 9,25 m, med tre språng av huggen sten och mörk undersida. Pelaren har
   kolonnetter och kapitäl. Ovanpå ligger en korsvirkesvåning med luckor på glänt och en bröstning av brädor, under ett
   tegeltak med nocken på 17,7 m och två skorstenar.
2. **Tullens torn** vid valvets vänstra sida, 2,9 m framför bron: sten, en utkragad korsvirkesvåning och eget tak.
3. **Magasinets framsida** intill bron: två svalgångar på knän och ett hisshus med arm och en hängande bal. Allt sitter
   över huvudhöjd.
4. **Vågen:** en stolpe med arm, balken med två skålar i kedjor, småvikter, och stenblocket med stadens vikter.
5. **Vågboden** med spåntak, disk runt om, böcker, rullar och en lykta.
6. **Varorna:** balar, säckar, krukor, korgar, kistor, fat och en lastad kärra, och oket. Oxarna under det rör sig sedan 42 och är figurers
   (`src/smart_actors/oxen.rs`).
7. **Gårdstrappans tak** i pantbanken, där man slog i huvudet på väg ner. Det sitter 3,3 m över stegen och 3,0 m över
   avsatsen, mot 2,6 förut. Över räcket är det fortfarande bara 1,63 m fritt, så ingen kan ta sig ut den vägen.

Ordningen är 1–6 i en leverans och 7 för sig.

## Krav

* Varje gånglinje i båda näten är fri i hela sin bredd, liksom vagnens väg och vändning, invånarplatserna, 5,9 m runt
  nod 479 och 486 och 2,5 m runt hissens två platser. Runt nod 484 är det fritt utom där stånd 01 redan stod.
* Allt fast under 2,5 m har kollision. Man kan gå under bron från alla håll och ut igen.
* Proven i `city::tallage` gäller oförändrade: folkets väg, hissen, sikten och hörseln.
* När det regnar söker folk skydd under bron, upp till 9 m från dess mitt. Ingen får hamna i stenen.
* Högst 0,2 ms mer per bildruta framför bron och på torget.

Formen görs i `scripts/tally` och packas i `assets/places/tally.bin`. `src/city/tally.rs` läser den.
