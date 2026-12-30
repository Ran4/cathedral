---
name: oppet-rum-i-ett-hus
description: "Cinder Rows verkstäder (levererade till 47, 2026-12-25) och det som är lätt att missa när ett hus får ett öppet rum eller front på två väggar; torkloftet (52) och det som ligger gömt i ett stängt hus"
metadata:
  node_type: memory
  type: project
  originSessionId: 29febfe3-f0a6-4532-aae9-df991c0d5671
  modified: 2026-12-29T08:55:53.604Z
---

Cinder Row och The Needle är tabeller i Tallys gatumall (`scripts/tally/streets.py`), levererade till 47 den 2026-12-25 från `vertical/t10-cinder`. Inte byggda när detta skrevs.

**Why:** läsarna hittade fel som inte syns i en Blender-bild: förhandsbilden ritar varken stadens korsvirke, kollisionen eller vägen in.

**How to apply:** när ett hus öppnas, kontrollera:
- att listan bredvid nätet står på kartan och inte räknas från gatans mitt
- att stadens stolpar och sylle är borta där fronten har en egen vägg
- att golvet följer marken i den klättrande staden
- att spelarens kropp (kvadrat, 0,352 m) kommer in förbi det som ställts utanför
- att huset har en rad i `CARVED`

**Torkloftet i Draper's Reach** (levererat till 52 den 2026-12-29, `1eb1fbb`, inte byggt då) visade vad som ligger gömt i ett stängt hus och syns när man går in:
- brons tak låg åt fel håll, inne i huset, och takkupans tak hängde ner genom innertaket
- fönster och stolpar i ytterväggen sticker fram genom innerväggen, och väggens syll blir en 22 cm hög tröskel i dörren
- husets tak sjunker 12 cm i mitten, så ett eget innertak behöver hänga lägre
- sök med strålar från rummet (`underlag/evidence/drapers/hal_loft.py`), och gå vägen med en kropp i båda städerna (`vandra.py`): en trappas tak i grova steg tar i huvudet

Jämför alltid mot dagens packfil del för del: så syntes det att en variabel som skrevs över hade flyttat taken på alla sex hallarna, fast bilden redan var godkänd.

Se [[rum-med-bakat-ljus]], [[rita-den-klattrande-staden-forst]] och [[stora-filer-bara-vid-leverans]].
