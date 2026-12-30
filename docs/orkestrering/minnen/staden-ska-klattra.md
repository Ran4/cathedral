---
name: staden-ska-klattra
description: "Terrängarbetet (vertikalitet) drivs från 2026-12-22 av Claude Code-sessioner i tmux; var läget, uppdragen och bevakningen finns"
metadata:
  node_type: memory
  type: project
  originSessionId: cad58060-f536-411c-9979-805e8544927e
  modified: 2026-12-23T19:45:51.044Z
---

Staden ska få verklig höjd: låga kajer, stigande gator, katedralen högst upp, byggnader kvar i XZ. Användaren räknar med 7–15 dagar för helheten och bad 2026-12-22 att Claude Code (Opus 5.6 xhigh, Ultracode) tar över helt från Codex, utan nya Codex-sessioner.

**Beslut av användaren 2026-12-22:** staden byggs som terrasser med trappgator och stödmurar upp till 30 m vid katedralen (inte en jämn backe, inte 16 eller 25 m). Det nya ljuset på husväggar och tak provade hen själv och bad om att få in i develop (gjort, på origin sedan 2026-12-23). Ljusare sten i husens bottenvåningar ska också in i develop utan att visas först ("visa mig inte bara kör"). Hen har tre Claude-konton, så veckogränsen är inget skäl att pausa; kontot byter hen själv. Inte /fast. Byggtaket: 80 % av datorn 00:00–08:30 och 40 % annars (tolkat som 16 och 8 av 20 trådar), i drift sedan 2026-12-22 16:12 genom systemd-timern cathedral-alibi-build-quota (skript: scripts/capped_verification/set_quota.sh).

**Beslut 2026-12-23:** orkestratorn får lägga in i develop och pusha till origin utan att fråga ("kör bara kör … glöm inte pusha också"), så länge det är grönt och granskat; aldrig force. Katedralens yttre ska göras om från grunden i en egen session (rollen katedral, `vertical/t8-katedral`), eftersom användaren tycker att den ser riktigt dålig ut; facit är `lore/inspiration_images/places/the_lanthorn/the_lanthorn_001.png`.

Nya staden ligger i develop sedan 2026-12-23 20:46 (`1528130`, bygge 27), platta staden är ännu förval; ska bli förval när allt är klart.

**Why:** användaren vill ha mer vertikalitet för att det är roligare, och höjden märks nere på gatan först när den samlas. Codex-sessionerna nådde sin användningsgräns; användaren vill se synliga spelresultat och löpande rapporter på svenska.

**How to apply:** Orkestratorn samordnar bara, i fönstret cathedralbevy:opus. Läs /home/ran/tmp/cathedralbevy/underlag/state/opus-orkester/ORKESTRATOR.md först, sedan lagen/ och leveranser/ där. Endast rollen integr skickar jobb till byggtjänsten, se [[capped-worker-gotchas]]. Dolda körningar enligt [[headless-drive-runs]].
