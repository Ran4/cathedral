---
name: bevy-relief-och-baksidor
description: "Två fällor som gjorde Blender-förhandsbilder av byggnader missvisande mot spelet (normalkarta läst som sRGB, baksidor som Blender ritar)"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 8eb28d16-df51-463a-a109-6b94589439da
  modified: 2026-12-24T11:09:31.686Z
---

2026-12-24, Old Sluice: förhandsbilderna i Blender såg rätt ut men spelet blev mörkt och gult med vita stenkanter och hål i muren.

1. Bevys KTX2-läsare går efter `ImageLoaderSettings::is_srgb` (standard true), inte efter formatet i filen. `materials::load_repeating_texture` duger därför bara till färgbilder. En normal- eller råhetskarta måste laddas med `is_srgb = false`, annars lutar varje normal snett nedåt och ytan får ingen sol.
2. Blender ritar ytors baksidor, spelet gör det inte. Förhandsbilder måste blanda in Transparent via Geometry → Backfacing.

**Why:** båda felen kostade en hel bygg- och bildomgång, och granskare läste symptomen som "för mörk sten" och "för stark relief".
**How to apply:** ser en egen textur för mörk ut i spelet, räkna bildpunkten baklänges (ACES) till ljus/albedo innan färgen ändras. `scripts/sluice/look.py` och `pack.py` har spelets ljus och ett hålprov att återanvända. Se [[lanthorn-exterior]] och [[staden-ska-klattra]].
