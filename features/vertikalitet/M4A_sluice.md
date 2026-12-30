Status: 2026-12-30 · Klar i develop. Båten hänger i kedjorna och vattenlinjen är mjuk sedan 52. Sedd i spelet i båda städerna. Rättelserna efter de första
bilderna ligger på `vertical/t10-sluice` och är inte byggda. Skymningen och farten är inte sedda.

# M4A · När den långa gatan tar slut

Facit är `lore/inspiration_images/places/the_sluice/the_sluice_001.png`: ett åttkantigt gammalt slusshus i grov,
lagad sten som stänger gatan. Mitt fram sitter en stor igenmurad valvöppning mellan två djupa lyftspår med trä och
kedjor. Lyfthjulet hänger från en bjälke uppe till vänster. Springor i stället för fönster, ett lågt mörkt sidovalv
till vänster, och till höger viker gatan av under utkragade hus.

Förut var slutet på Cut en rak mur på 50 m med två svarta plana skivor.

## Vad som gäller (kontrollerat mot koden 2026-12-24)

- Huset är `named_old_sluice`: X −238,5 till −188,5 och Z −448 till −406, solitt. Framsidan vetter mot Cut (+Z).
- Nod 8 står 0,375 m framför framsidan vid X −213,375. Kroppen har 23 mm till godo. Inget under 2,5 m får gå
  längre fram än Z −406.
- Dörr 730 sitter mitt på baksidan (kant 0) och är kvar med sitt vanliga blad. Boende står 1,1 m framför framsidan
  och västra sidan. Gränden längs östra sidan är 2,2 m bred. Råttorna samlas vid (−213,5, −400).
- Allt är torrt. Alders hemlighet om det rätta valvet sägs inte ut. Ingen ny mekanik och inga nya personer.
- I den klättrande staden faller Cut mot slussen, från 8,6 m vid Z −300 till 2,5 m vid porten. Marken står 0,6–1,0 m
  över husets golv längs framsidan och i höjd med det på baksidan.

Överspelat: gränsen "enbart kant 2", den raka fronten, anropen `adapt_openings` och `wall_cuts`, M2 som byggare och
bildmapparna under `/tmp`. `vertical/m4a-sluss` är en äldre rak front för den platta staden och byggdes aldrig in.

## Vad som byggs

1. **Slusshuset**, omkring 21 m brett vid foten och 15 m till takfoten, mitt i Cut. Tre murplan i höjdled med nötta
   avsatser, valv, lyftspår, nisch, springor, bjälkhuvuden, lågt skiffertak.
2. **Lyfthjulet** på en bjälke från det övre vänstra hörnet, med kedjor som slutar över huvudhöjd.
3. **Till vänster** ett lågt mörkt valv i en länga med plankad övervåning. Ett galler stänger det, och bakom gallret
   faller ljus in på en gård.
4. **Till höger** ett smalt hus nästan lika högt som porten, två lägre med utkragade våningar, och en lykta på en arm.
   Den tänds när dagsljuset går, som lyktorna vid de stora trapporna.
5. **Sidorna och baksidan** i samma sten, med dörr 730 på sin plats.

Slusshuset följer gatans höjd vid X −213,5. Baksidan följer husets golv, för där sitter dörren.

## Hörnen

De sneda sidorna lämnar en ficka på var sida, högst 3 m djup, där det i dag är solitt. Spelaren kan gå in dit. Inget
i gångnätet ändras: det som är fast ligger alltid inom husets gamla grund, och folk går där de alltid har gått.
Ingen ska kunna stå så djupt att en vakt på gatan inte når (`CUSTODY_REACH_M`, 3 m), så kärra, stege och virke står
längst in. I den klättrande staden har marken hål under husen, och där får fickorna egna golv.

## Formen

`scripts/sluice` gör modellen och texturerna. Modellen packas i en fil som både spelet och förhandsvisningen i Blender
läser. Se `scripts/sluice/README.md`.

## Prov

- Inget fast utanför husets gamla grund under 2,5 m, i båda städerna.
- Kroppen kommer in i och ut ur fickorna, fastnar inte och kan inte gå igenom.
- Kollisionen stämmer med `collision_footprints.json` överallt utom där hus har huggits ur efter bakningen.
- Farten: högst 0,2 ms mer per bildruta framför porten.

- Reliefen läses som tal och inte som färg. Annars får murarna ingen sol.
- `pack.py` packar inget hus som man ser rakt igenom från gatan.

Kameror: från Cut på 38, 60 och 90 m, lorens vinkel, snett från höger och vänster, uppåt mot hjulet, hällarna, vänstra
lyftspåret, längs gränden i öster, baksidan med dörren. Båda städerna, dag, kväll och skymning.

## Rättat efter de första bilderna

- Stenen var mörk och varje kant lyste vit: reliefen laddades som färg, så varje sten lutade nedåt.
- Man såg himlen genom vänstra lyftspåret. Spelet ritar inga baksidor, och det gjorde förhandsbilderna.
- Plattorna framför porten såg ut som utspridda diamanter. Nu ligger slitna hällar i gatans riktning.
- Stången tvärs över porten var kanten på en gatubro som staden alltid har lagt inne i det gamla solida huset. Den
  byggs inte längre (`standing` i `src/city/spans/galleries.rs`).

## Småfel rättade till 52

Skrivet 2026-12-29, inte byggt. Sett i bilderna av bygge 50.

- Stenkanterna i gränden lyste när solen strök längs muren. Reliefen är flackare där den var brantast.
- Skiften hoppade där framsidan möter baksidan i staden som klättrar. Bilden följer nu höjden över gatan, och ett prov håller det.
- Man såg himlen genom en springa i det smala huset till höger, och dörrkarmen på baksidan skar i stenen bredvid.
- Lasten på handkärran var kantig som en slipad sten. Där ligger tre säckar.
- De slitna hällarna framför porten var fyra gånger så ljusa som gatan och såg ut som utlagda papper. De är knappt dubbelt så ljusa.

## Den sista båten, till 52

Skrivet 2026-12-29 efter orkestratorns ja (1047), inte byggt. **Båten är vår.** Loren säger att floden gick här och leddes om.

- En båt hänger i lyfthjulets kedjor där vattnet stod, 3,55 m över gatan, lite på sned. Kedjorna går runt under skrovet
  upp till en ring, och båda ändarna av hjulets kedja sitter i den.
- Porten är mörkare upp till samma höjd, av grått slam. Överkanten är mjuk och ojämn, högst i hörnen, och regnet har dragit
  ränder neråt (bilds önskan i 1057). Ingen grön ton, för loren vill inte ha något sken här. Linjen slutar vid porten, för
  husen bredvid är yngre.
- Lägsta punkten är 3,03 m, så ingen kan gå in i den och den har inget hinder.
- Den syns fritt från The Cut: 88 bildpunkter bred på 38 m och 38 på 90 m, i en bild som är 1920 bred.
- Trianglar: 98 198, gränsen är 110 000.
