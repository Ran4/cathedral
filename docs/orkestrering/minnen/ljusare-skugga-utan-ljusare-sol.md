---
name: ljusare-skugga-utan-ljusare-sol
description: Mark eller väggar för mörka i skugga men rätta i sol - höj diffuse_occlusion över 1 i skuggaren i stället för att ljusa materialet
metadata:
  node_type: memory
  type: project
  originSessionId: b63dc819-c224-4af2-91af-f9d8332b0703
  modified: 2026-12-24T20:41:45.751Z
---

Är en yta för mörk i skugga men lagom i sol ska materialet inte göras ljusare, för då blir torgen i solen för ljusa. I ett eget Bevy-material (0.19) går det att multiplicera `pbr_input.diffuse_occlusion` med mer än 1: det förstärker bara det indirekta ljuset. Så gjordes gatorna den 2026-12-24 (leverans 688, `assets/shaders/street_ground.wgsl`).

**Why:** orkestratorn ville ha läsbar gatsten i gränderna (23 av 255) utan ljusare torg.

**How to apply:** `ambient_light()` multiplicerar även speglingen med samma tal, så dela `reflectance` med roten ur lyftet och höj `specular_occlusion` lika mycket, annars lyser pölar som snö (se [[blankt-under-tak-ser-ut-som-sno]]). Dag och natt skiljs på färgen i `lights.ambient_color`: varm på dagen, vit under moln, blå på natten. `StandardMaterial` kan inte detta. På natten (leverans 737) ska lyftet räknas ur ytans egen ljushet och inte vara ett fast tal: när leran gjordes hälften så ljus blev 2,2 gånger verkningslöst. Sänk inte färgen på natten, för då lyser lyktorna sämre på marken. Räkna på spelets egen bild (ACES baklänges, bloom av), för ritaren visar natten för ljus: den gav 20 där räkningen gav 4. Ritaren `scripts/gator/look.py` visar det i den klättrande staden, se [[rita-den-klattrande-staden-forst]].
