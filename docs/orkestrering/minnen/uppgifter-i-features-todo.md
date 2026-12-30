---
name: uppgifter-i-features-todo
description: "Nya uppgifter från användaren ska in som md-fil i features/ och rad i features/TODO.md, inte bara i orkestratorns egen logg"
metadata:
  node_type: memory
  type: feedback
  originSessionId: cad58060-f536-411c-9979-805e8544927e
  modified: 2026-12-23T22:25:58.898Z
---

När användaren ger en ny uppgift: skapa en markdownfil i `features/` (några ord räcker), lägg en rad överst i `features/TODO.md` under "Gör dessa grejer" och i `features/order.json`. När den är klar: `git mv` till `features/implemented/`, raden till "Färdiga features" med `[färdig: yyyy-mm-dd hh:mm]`, och till `finished` i order.json. Reglerna står i `features/AGENTS.md` och `orchestration_prompt.md`.

**Why:** 2026-12-23 frågade användaren "Ska det inte ligga vid features/TODO.md och som en markdownfil i features?" efter att orkestratorn hade fört katedralen bara i sin egen logg. Listan är användarens överblick och överlever en session.

**How to apply:** gäller allt användaren ber om som inte är klart i samma svar. `ORKESTRATOR.md` används bara för körläget. Se [[staden-ska-klattra]].
