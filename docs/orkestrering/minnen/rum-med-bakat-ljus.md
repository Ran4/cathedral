---
name: rum-med-bakat-ljus
description: "Så ritas ett mörkt rum billigt i cathedralbevy - unlit StandardMaterial med ljuset i hörnfärgerna, och förhandsbilden i Blender blir då exakt spelets"
metadata:
  node_type: memory
  type: project
  originSessionId: d124d940-27c7-42c8-8eae-f6ce8ca9e423
  modified: 2026-12-25T14:59:33.445Z
---

The Hungry Ox (2026-12-25, leverans 757, till bygge 46) ritas med vanliga `StandardMaterial { unlit: true }` och ljuset bakat i hörnens färg. Dagsljuset i dörrarna är samma ytor en gång till med `AlphaMode::Add` och himlens färg. Ingen egen materialsort, inga lampor inne.

**Why:** natten till 2026-12-25 visade mätningen att egna materialsorter (`ExtendedMaterial`) kostar omkring 1,2 ms i hela staden. Bevy lägger ingen exponering på `unlit`, så färgen är värdet före tonkurvan, precis det som förhandsbilden i Blender räknar med. Det var läst i källan och räknat, och har sedan bekräftats i spelbilderna av 46 (2026-12-25): rummet ser ut som förhandsbilden.

**How to apply:** kedjan ligger i `scripts/hungry_ox` (form, bake, mesh, pack, look). `mesh.join` slår ihop trianglar där ljuset är jämnt och nästan halverade antalet. Additiva lager behöver `fog_enabled: false`, annars lyser deras svarta kanter i dis. Leta efter hål före leverans: se [[leta-hal-med-stralar]]. Låt en läsare spela upp provens villkor på den packade filen före leverans. Se även [[lyktljus-i-forhandsbild]] och [[blankt-under-tak-ser-ut-som-sno]].
