---
name: spar-ar-inte-det-man-ser
description: simuleringens positionsspår visar inte vem som syns på natten; spelet ritar folk gå in genom sin dörr och gömmer dem
metadata:
  node_type: memory
  type: feedback
  originSessionId: 267a33db-62ac-4410-86e7-891ef01b988e
  modified: 2026-12-29T17:30:00.302Z
---

2026-12-29: ur `--trace-positions` slöt jag att grupperna vid katedralen stod kvar hela natten, och gav folk ett fel att rätta. Bilderna klockan 23 var tomma. Simuleringen har inget inomhus: den som vilar står kvar på sin plats i spåret, men `src/smart_actors/home_doors.rs` ritar hen gå in och gömmer hen. Spåret skriver dessutom bara den som rör sig, så den som saknas har stått still.

**Why:** ett räknat fel som inte är sett i spelet kostar andra arbete.
**How to apply:** räkna synliga ur spåret bara på dagen, och kontrollera ett fynd om folk mot en bild vid samma klockslag innan det lämnas som fel. Se [[anvandaren-spelar-med-1000-extra]] och [[prova-det-som-syns]].

**Tillägg 2026-12-29 (ärendena i 53):** det gäller åt andra hållet också. På ark och i halv storlek såg jag folk tydligt i 19 av 60 bilder, fast någon var i sikte i 43. Folk i skugga på 20 meters håll är 60–80 bildrader höga och lika mörka som gatan. Klipp ut och förstora platsen där spelets kvitto (`shot` med `CATHEDRAL_DRIVE_RESIDENT_EVIDENCE=1`) säger att någon står, innan en gata kallas tom.
