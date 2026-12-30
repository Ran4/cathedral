---
name: enkel-form-mot-nara
description: "En form för håll måste ritas från samma kamera som den riktiga före leverans; ljuset, gallren och de vita ytorna blir annars fel och porten hoppar vid gränsen"
metadata:
  node_type: memory
  type: project
  originSessionId: 4c27a403-3630-4b39-a0ef-9495c6a1a53f
  modified: 2026-12-29T16:33:56.610Z
---

Stadsportarna till bygge 53 (2026-12-29, leverans 1105, `scripts/gates`, `src/city/gates/works.rs`): den enkla formen som tar över vid 120 m var fel i alla fyra första gången den ritades från samma kamera som den riktiga. Valvet blev svart, det kalkade valvet brunt, luckorna ett schackbräde och gallret en hel skiva.

**Why:** den enkla formen har så få hörn att de alla ligger i skuggiga vinklar, så skuggräkningen gör den för mörk, och smuts och kalk som räknas per hörn drar ut sig över hela ytan. Trianglarna och provet säger inget om det.

**How to apply:** låt den enkla formen ta ljuset från den riktiga formens hörn i närheten (`lit` i `scripts/gates/packer.py`, 70:e percentilen i samma material), dela långa ytor där färgen ändras, och rita båda från samma kamera (`--far yes`) före leverans. Se [[hornen-ar-langt-bort]] och [[stora-former-syns-pa-hall]].

**Tillägg 2026-12-29 (promenaden i 53):** titta också på hus mitt i bytet. Fronterna tonar över 8 m (`CHANGE_M` i `src/city/fronts.rs`), och den som stannar där ser väggarna som ett raster och himmel genom taket. Det syns bara i full storlek, inte på ark, och missades därför i 51.
