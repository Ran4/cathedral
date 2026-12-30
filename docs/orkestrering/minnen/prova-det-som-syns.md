---
name: prova-det-som-syns
description: "Ett prov om utseende ska räkna ut det som når ögat (dimma, genomskinlighet, ordning), inte fråga vilken färg ett material har"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 267a33db-62ac-4410-86e7-891ef01b988e
  modified: 2026-12-24T20:44:15.056Z
---

Ett prov om hur något ser ut ska räkna fram det som syns, genom dimma och slöjor, och inte bara kontrollera materialets egen färg. Orkestratorn bad om det 2026-12-24 efter att en rättning av bandet vid horisonten gått in i 43 utan verkan.

**Why:** Diset vid horisonten står 2 300 m bort med `fog_enabled`, så spelets dimma täcker det helt. Provet var grönt och förhandsbilden såg rätt ut, men inget ändrades i spelet.

**How to apply:** Lägg ihop lagren som shadern gör, jämför med det som ska synas bredvid, och ta med den gamla lösningen som motfall. Det som ska ha egen färg långt bort måste ha `fog_enabled: false`. Se också [[ljusare-skugga-utan-ljusare-sol]] och [[lyktljus-i-forhandsbild]].
