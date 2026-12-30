---
name: hornen-ar-langt-bort
description: "Nästan nio av tio trianglar i cathedralbevy ligger mer än 120 m bort; afar.rs ger enkla former där, och bildvärdens ting-tabeller räknar dem per namn"
metadata:
  node_type: memory
  type: project
  originSessionId: b63dc819-c224-4af2-91af-f9d8332b0703
  modified: 2026-12-25T14:05:05.556Z
---

Räknat 2026-12-25 (leverans 781) låg 89 procent av trianglarna i sikte på Wickmarket 262 och 86 procent vid The Cut −166 mer än 120 m bort. Ökningen från bygge 38 till 46 var till sju åttondelar sex nya platser, inte folket. Regeln är `src/city/afar.rs` (leverans 784, till 47): varje stort nät får en enkel form bortom 120 m, och spaken `CATHEDRAL_FINE_EVERYWHERE=1` tar tillbaka allt. När det här skrevs var den inte byggd eller mätt, så att hörnen är orsaken till tiden är en misstanke.

**Why:** en ny plats på 100 000 till 200 000 trianglar kostar i varje vinkel där den ligger i synfältet, också på 400 m håll, i förpasset, huvudpasset och solens fyra skuggkartor.

**Fälla:** Bevy 0.19 kan mäta avståndet för solens skuggor från fel vy (kamerans id slås upp i fel värld, `bevy_render/src/view/mod.rs`, leverans 793), och då tappar allt med `VisibilityRange` skuggan en hel körning. Ett snabbt mätvarv kan bero på det, så kontrollera skuggorna på bild.

**How to apply:** räkna utan att starta spelet: `C-stad-open-ting.tsv` i bildkörningarnas `bilder/` har antal trianglar per namn och fyrametersruta, och `underlag/evidence/gator/horn778/forteckning.py` lägger på synfält och avstånd (stämde inom 2 procent på Wickmarket). Den som bygger något nytt i kod märker det som är för smått för håll med `MeshData::finely`. Se [[materialsorter-kostar-per-grupp]] och [[stora-filer-bara-vid-leverans]].
