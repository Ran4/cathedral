---
name: materialsorter-kostar-per-grupp
description: "Egna ExtendedMaterial utan bindless kostar processortid i Bevy 0.19 (0,9-1,3 ms för 26 material); använd Over<E>, och håll tal i en tabell med MeshTag"
metadata:
  node_type: memory
  type: project
  originSessionId: b63dc819-c224-4af2-91af-f9d8332b0703
  modified: 2026-12-25T13:45:00.005Z
---

Den 2026-12-25 visade en spak (leverans 742) att markens, väggarnas och hällarnas egna material kostade 0,9 till 1,3 ms per bildruta. Tiden låg i väntan på renderaren, inte på grafikkortet och inte i ritanropen. Rättningen är leverans 743: `Over<E>` i `src/materials.rs` (bindless) och ett enda markmaterial med en tabell som nätets `MeshTag` slår i. Den gav 0,65 till 0,81 ms i 45 (leverans 754), och 0,45 till 0,79 var kvar till golvet. Samma hörnlayout i alla stadens nät (leverans 756), kläderna i en grupp och tangenter bara under reliefer (772) är inne i 46.

**Why:** Bevy 0.19 gör en bindgrupp och ett beräkningsanrop per sats av nät i varje bildruta, och två materialgrupper delar aldrig sats. I skuggpassen spelar gruppen ingen roll, men pipelinen följer både materialsorten (`TypeId`) och nätets hörnlayout, så varje sort och varje layout blir en egen sats i varje skuggvy (solen fyra, en lykta sex). 743 påstod motsatsen och var fel. Det påverkar bilden mindre än jag trodde: i 46 halverades satserna (96 till 54) och det gav bara 0,17 till 0,25 ms, alltså omkring 0,004 ms per sats (leverans 778). Priset 0,02 till 0,03 i leverans 768 var ett samband och ingen orsak. Kvar mot 38 var kortets arbete med hörnen, se [[hornen-ar-langt-bort]]. `render/bin_unpacking/compute_shader_invocations` delat med 64 i `perf_summary.json` är ungefär antalet satser, och följde bildtiden från 38 till 43 (leverans 768).

**How to apply:** en ny sort ska vara `#[bindless]` genom `Over<E>`, inte ett bart `ExtendedMaterial`: Bevy letar annars fel tabell när materialet ändras och läcker minne vid varje vädersteg. Tangenter ska bara finnas under en normalkarta, men ta inte bort dem rakt av: Bevy vänder normalen på baksidan av `double_sided` material bara i nät utan tangenter (`prepare_world_normal`), se `src/city/tangents.rs` och leverans 772. Ge nya nät samma attribut som stadens övriga (`painted` i `src/city/mod.rs`), och tänk på att `Mesh::merge` klipper av nätet om bara det ena har färg. Flyttas färg eller skrovlighet ur `StandardMaterial` till skuggaren måste SSAO räknas om där, för `pbr_input_from_standard_material` har redan använt dem. Se [[ljusare-skugga-utan-ljusare-sol]] och [[blankt-under-tak-ser-ut-som-sno]].
