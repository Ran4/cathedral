---
name: tunna-stolpar-utan-adring
description: Smalt virke ur add_oriented_box blir slätt och rödbrunt; lägg ådringen med bell_square::grain och jämför färg som rött mot blått
metadata:
  node_type: memory
  type: project
  originSessionId: d124d940-27c7-42c8-8eae-f6ce8ca9e423
  modified: 2026-12-25T11:10:06.492Z
---

`add_oriented_box` och `add_awning_batten` i `src/city/mod.rs` lägger 7 m virke på en bild. En stolpe på 8 cm får då 12 av 1 024 bildpunkter och ser ut som slät, målad metall. `ombreval_timber` med stadens grundfärg är dessutom dubbelt så röd som torgens ek (rött mot blått 3,6–4,4 mot 1,95).

**Why:** bild fällde stolparna i WM17 och WM20 på Wickmarket (760, 2026-12-25). Felet satt i alla stånd i staden, och syns först när kameran står nära.

**How to apply:** kör `bell_square::grain(mesh, hörn, längs)` efter varje del (2 m per bild, finare för smala stolpar), och välj `chandlery.oak` eller en grå pensel. Pröva med meter per bild längs varje triangelsida, som i `market_stalls::tests`. Skalas nätet efteråt (`with_scale`) måste skalan in i bildkartan, annars blir trådar och ådring utdragna. Se [[bevy-relief-och-baksidor]] och [[lyktljus-i-forhandsbild]].
