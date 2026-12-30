---
name: anvandaren-spelar-med-1000-extra
description: "Användaren har 1 000 extra invånare i sin egen config, så bilder och domar med 0 extra visar inte det hen ser"
metadata:
  node_type: memory
  type: project
  originSessionId: 267a33db-62ac-4410-86e7-891ef01b988e
  modified: 2026-12-26T08:54:45.785Z
---

Användaren spelar själv med `extra_ambient_npcs: 1000` i sin config.ron, medan förval och nästan alla bildkörningar har 0 (orkestratorn, 2026-12-26, efter leverans 954).

**Why:** promenaden på bygge 49 togs med 0, och domen "gatorna är tomma mitt på dagen" gäller då inte säkert det användaren ser. Fler invånare gör också att fler hus är bebodda och får tända fönster.

**How to apply:** ta promenader och bilder av gator, folk och kvällsfönster både med `CATHEDRAL_EXTRA_NPCS=0` och `=1000`, och skriv vilket det är. Tomma gator löses med de personer som finns, inte med nya. Se [[crowd-knob]] och [[no-procedural-characters]].
