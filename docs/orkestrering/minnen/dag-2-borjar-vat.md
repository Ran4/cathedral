---
name: dag-2-borjar-vat
description: "Bilder från dag 2 klockan 12 är tagna strax efter ett skyfall, så en \"torr\" bild visar våta gator om man inte låter klockan gå ett dygn först"
metadata:
  node_type: memory
  type: project
  originSessionId: b63dc819-c224-4af2-91af-f9d8332b0703
  modified: 2026-12-24T13:46:58.053Z
---

Den förvalda dagen 2 har skyfall fram till omkring 12:00. `weather clear` i ett drive-skript tar bort regnet men inte vätan: gatorna torkar på 6–10 speltimmar dagtid. 2026-12-24 togs gatornas "torra" bilder några sekunder efter skyfallet, och pölarna lästes som ett fel i torrt väder.

**Why:** bilderna visades för användaren som en torr klar dag, och rättelsen räknades först mot fel väder.

**How to apply:** för torra bilder, börja med `weather clear; key KeyT; key KeyT; sleep-sim 60; key KeyT` (ett dygn på 60×, samma klockslag efteråt). Kontrollera raden `[weather] …` i `logs.jsonl`. Se också [[headless-drive-runs]] och [[staden-ska-klattra]].
