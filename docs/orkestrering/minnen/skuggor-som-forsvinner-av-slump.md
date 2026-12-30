---
name: skuggor-som-forsvinner-av-slump
description: "Saknar folk, hundar och statyer solens skugga i en körning är det Bevys kameranummer (bekräftat 2026-12-26, löst i 47), inte ändringen man prövar; kolla skuggorna innan två mätlägen jämförs"
metadata:
  node_type: memory
  type: project
  originSessionId: 267a33db-62ac-4410-86e7-891ef01b988e
  modified: 2026-12-26T00:03:27.491Z
---

2026-12-25: i en körning av 46 med tre mätspakar saknade folk, hund och staty skugga. Först fick spaken för kläderna skulden, men statyn har inga kläder. Orsak: Bevy 0.19 `prepare_view_uniforms` slår upp kameran med huvudvärldens entitets-id i renderarens värld. Krockar det med en skuggvy räknas `VisibilityRange` från fel plats hela körningen.

**Why:** felet beror på id vid start, så en enda körning säger inget om ändringen man prövar, och ett varv utan skuggor ser snabbare ut i mätningar.

**How to apply:** titta på vad mer som saknar skugga innan en spak får skulden. Rättningen är `src/scene/namesake.rs` (till 47), loggraden `[shadows] a shadow view had the number of the camera`. Bekräftat på 47b 2026-12-26: `CATHEDRAL_NAMESAKE=stay` tar bort skuggorna, rättningen ger dem tillbaka, och en av sex vanliga starter fick krocken av sig själv. Program före 47 har felet kvar, så ta en skuggbild sist i varje mätvarv av dem. Se [[prova-det-som-syns]].
