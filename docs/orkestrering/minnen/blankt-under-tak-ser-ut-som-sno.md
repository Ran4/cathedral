---
name: blankt-under-tak-ser-ut-som-sno
description: "Bevys skuggljus (GlobalAmbientLight) speglas i blanka ytor även under tak och på natten, så pölar och våta golv blir vita eller blå; förhandsbilder i Blender visar det inte av sig själva"
metadata:
  node_type: memory
  type: feedback
  originSessionId: ccd362a8-79e1-452b-b72e-72c58624fd89
  modified: 2026-12-24T13:08:52.481Z
---

2026-12-24, Coswalds gård: pölarna under verkstadens loft såg ut som snö i spelet, och pölar ute lyste blått på natten. Skuggljuset kommer lika från alla håll och vet inget om tak. Blenders bild visade ingenting, för den saknade den speglingen.

**Why:** det kostade en bildomgång, och orkestratorn och bild fick påpeka det.
**How to apply:** ingen blank yta (låg strävhet, reflectance över cirka 0,2) under tak; ge golvet där ett eget matt material. Ute: `WeatherReactiveMaterials::mirror_by_day`, omkring 0,2 på dagen. `scripts/coswald/look.py` (`mirrored`) har spelets formel för förhandsbilder. Se [[bevy-relief-och-baksidor]] och [[lanthorn-exterior]].
