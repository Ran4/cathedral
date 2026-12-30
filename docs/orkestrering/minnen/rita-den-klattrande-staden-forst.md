---
name: rita-den-klattrande-staden-forst
description: Förhandsbilder och mått ska alltid göras i den klättrande staden först; det som följer ett hus måste ha husets eget lyft
metadata:
  node_type: memory
  type: feedback
  originSessionId: 0b320419-6aa7-4e3d-ab2a-7eb16dfe5a67
  modified: 2026-12-24T15:55:16.844Z
---

Rita alltid förhandsbilder ur den klättrande staden (terraces) också, helst först. Den är spelets förval.

**Why:** 2026-12-24 stoppades bygge 41. Stenramarna på magasinets gavel satt 0,68 m för högt, för hela platsen ställdes på torgets lyft (`town_lift("named_tally_bridge")`) medan huset har sitt eget. Alla förhandsbilder var från den platta staden, där skillnaden inte syns.

**How to apply:** Det som följer ett hus (fönsterramar, band, luckor) ställs på det husets `town_lift`, det som står på marken på gatans höjd. Husens höjder finns i `src/city/foundations/houses.tsv`. Lägg till ett prov som jämför i båda städerna. Se [[staden-ska-klattra]].
