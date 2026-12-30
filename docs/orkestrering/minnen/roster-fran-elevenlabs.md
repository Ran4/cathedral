---
name: roster-fran-elevenlabs
description: "Användarens beslut 2026-12-30: invånarnas röster kommer från ElevenLabs v4 Turbo med röster ur deras bibliotek, främst permanenta, aldrig de 30 egna platserna"
metadata:
  node_type: memory
  type: project
  originSessionId: 75f81532-6232-4269-abb2-1e41a2901424
  modified: 2026-12-30T04:53:44.518Z
---

Användaren valde 2026-12-30 ElevenLabs v4 Turbo (`eleven_v4_turbo`) för invånarnas röster. Klart och i develop 2026-12-30 (`features/implemented/elevenlabs_roster/`): 98 ms till första ljudet i median. Regi, strömmat svar och "alltid ett tecken" är förslag i egna filer i `features/` och väntar på användarens ord.

**Why:** tiden till första ljudet är viktigast för hen: 0,1 s mot 1,5 s för `tts-1`, mätt från hens dator. Ingen karaktär är så viktig att den ska ta en av kontots 30 egna röstplatser, och hen orkar inte välja röster själv.

**How to apply:** välj röster åt hen ur ElevenLabs bibliotek, helst de permanenta (elva års uppsägningstid), och skapa inga egna. sven, conny och ilse behöver inte låta som förut. Bara engelska räcker. `ELEVENLABS_API_KEY` ligger i `.env` i repots rot, inte i `prompt_playgound/.env`.
