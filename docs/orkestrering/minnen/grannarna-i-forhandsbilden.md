---
name: grannarna-i-forhandsbilden
description: "Rita allt som staden själv ställer intill en ny form ur spelets egen regel, annars syns inte det som skymmer eller täcker den förrän i spelet"
metadata:
  node_type: memory
  type: project
  originSessionId: 4c27a403-3630-4b39-a0ef-9495c6a1a53f
  modified: 2026-12-29T16:22:40.104Z
---

Stadsportarna i bygge 53 (2026-12-29, leverans 1140): förhandsbilderna hade stadsmuren på gissade ställen, 29 m från portarna. I spelet stod murens ändar mitt i två av portarna, täckte en tredjedel av valvet och dolde en dörr och en lucka som jag själv hade ritat.

**Why:** Blender-scenen ritade grannarna som ungefärliga lådor. Räkningen på packfilen prövar bara den egna formen, så inget prov sa ifrån.

**How to apply:** räkna grannarnas läge ur samma regel som Rust-koden (`wall()` i `scripts/gates/scene.py` är mallen) innan förhandsbilden visas, och lista vad av det egna som hamnar inuti ett hinder. Lägg inte egna nät i `city.paving`: `src/city/gator.rs` tar allt i det materialet och ritar det med gatans bild; använd `tally::Stuff::flags`. Se [[rita-den-klattrande-staden-forst]] och [[kontrollrakna-siktlinjer]].
