Status: 2026-12-30 · Klar. M0 och M1 är i develop (`85b592e`), hela sviten är grön och rösterna är provade på riktigt i spelet.
M2 och M3 är inte beställda och har egna filer: `features/implemented/roster_regi.md` och `features/implemented/roster_strommat_svar.md`.

# Röster från ElevenLabs

## Slutprovet, 2026-12-30 05:26

Ett dolt spel med riktiga röster, riktig språkmodell och en tyst utgång, på `160c847`. 27 skrivna frågor till Ede of the
Needle, Corin Skell och Renna Tapster, och en inspelad mening genom mikrofonen.

| | Mål | Mätt |
|---|---|---|
| Till första ljudet, median över 33 repliker | under 300 ms (M0), under 200 ms (M1) | **98 ms**, sämst 186 |
| Repliker i samtal på en anslutning som redan var öppen | | 28 av 30 |
| Från replik till att spelet börjar spela rösten, median | | 132 ms, sämst 215, utom en replik som köade 4,4 s efter en annan röst |
| De tre personerna | var sin röst | `poppy`, `sterling` och `emmaline` |
| Mikrofonen mot OpenAI Realtime | | fungerar, 750 ms till färdig text |
| Nycklarna i loggar och filer | 0 | 0 träffar i 365 filer |
| Krediter | högst 3 700 | 1 238: 5 632 tecken, 0,22 per tecken |

"Till första ljudet" räknas från att repliken är sagd. Språkmodellens tid ligger före det och är längre: de skrivna frågorna
fick röst efter 2,6 s i median.

## Vad som blev annorlunda än planen

- **En röst som sover väntar spelet på i högst 2,5 s.** Sedan visas repliken bara som text, nästa person får tala, och
  rösten väcks klart i bakgrunden.
- **Anslutningen öppnas med `reqwest`** (`websocket.rs`), också mikrofonens. `tungstenite` skriver annars hela anropet, med
  nyckeln, i loggen på nivån `trace`.
- **Dolda spel utan ljud köper inget tal.** Med `CATHEDRAL_HEADLESS_AUDIO=1` gör de det.
- **Mikrofonen stängs medan en molnröst är på väg**, och inte först när ljudet har kommit.
- **Nästa röst börjar 0,4 s efter den förra**, också med de lokala rösterna. Förut väntade den på att repliken skulle ha
  hunnit läsas.
- **Repliker utan ord**, som "…", får ingen röst.
- **Ett gammalt fel rättades:** spelet sa ibland "NPC voice could not start" om en röst som just hade hörts till slutet
  (`3b5091d`). Så hade det varit sedan 2026-07-10.

## Om provet körs igen

- **Räkna väckningen i tecken, inte på kontot.** Kontots siffra visade 0 använda krediter direkt efter väckningen och hann
  ikapp först senare. En spärr som läser saldot efter väckningen stoppar alltså ingenting. Väckningen säger 3 217 tecken på 79
  anrop, omkring 700 krediter.
- **Läs siffrorna** med `first_sound.py` ur spelets logg.
- **Med en ren null-utgång mäter man fel**, för den tar emot ljudet utan takt. Slutprovet hade en egen ljudserver med bara tysta
  utgångar. Skripten ligger utanför repot, i `~/tmp/cathedralbevy/underlag/evidence/roster/sista-provet`.

# Uppdraget

Användaren beslutade 2026-12-30: invånarnas röster i molnet ska komma från **ElevenLabs v4 Turbo**
(`eleven_v4_turbo`), och olika personer ska ha olika röster. Hen vill inte välja röster själv, vill
främst ha de permanenta och vill **inte** att de 30 egna röstplatserna på kontot används.
sven, conny och ilse behöver inte låta som förut.

**Det brådskade:** OpenAI stänger `tts-1`, som spelet använde förut, den 6 januari 2027
(<https://developers.openai.com/api/docs/deprecations>).

## Varför

| Mätt från användarens dator, sex repliker två gånger | v4 Turbo | `tts-1` |
|---|---|---|
| Till första ljudet, median (öppen anslutning) | 101 ms | 1 486 ms |
| Sämst | 287 ms | 3 250 ms |

Förut delade 1 519 personer på tre röster, och alla kvinnor hade samma (`default_voice_key` i
`crates/cathedral-sim/src/lore.rs`).

## Filer här

| Fil | Vad |
|---|---|
| `assets/world/voices.json` | 63 röster (`pool`) och vem som har vilken (`cast`, alla 519 författade personer med en reserv) |
| `cast_voices.py` | gör `voices.json`. Huvudpersonerna är valda för hand i `MAIN`, resten efter kön, ålder och sätt att tala |
| `wake_voices.py` | anropar varje röst en gång, se *Kalla röster* |
| `first_sound.py` | läser ur en sessions `logs.jsonl` hur länge spelaren väntade på rösterna |

45 av rösterna har elva års uppsägningstid i ElevenLabs system, vilket tolkas som deras permanenta
"Infinity voices". 386 av de 519 har en sådan. De andra 18 rösterna har två års uppsägningstid och
täcker gamla och barn, som de permanenta saknar. Använd aldrig deras *Default voices*: de stängs 2026-12-31.
Alla 63 är provade med v4 Turbo 2026-12-30.

## M0: rösterna i spelet

1. **Ny molnröst** i `crates/cathedral-backends` i stället för `tts_cloud.rs` mot OpenAI. Kratet har redan
   `tokio-tungstenite` och ett mönster i `stt_realtime.rs`.
   * `wss://api.elevenlabs.io/v1/text-to-dialogue/stream-input?model_id=eleven_v4_turbo&output_format=pcm_24000`,
     nyckeln i huvudet `xi-api-key`. Modellen finns inte på den vanliga text-to-speech-adressen enligt dokumentationen.
   * Först `{"voices":[ID]}`. v4 Turbo tar **en** röst per anslutning.
   * Sedan `{"inputs":[{"text":"… ","voice_id":ID,"new_turn":true}]}` och `{"flush":true}`. Utan `flush`
     väntar tjänsten på ungefär 40 tecken och 8 ord.
   * Svaren har `audio` (base64, 16 bitar, mono, 24 kHz). `is_final_audio_for_turn` är slutet på repliken, provat.
     Fel har `error`, `message` och `code`.
   * Servern stänger efter 20 s utan meddelande. `{"keep_alive":true}` håller den öppen.
   * <https://elevenlabs.io/docs/eleven-api/guides/how-to/websockets/realtime-tdd.md>
2. **Nyckeln** `ELEVENLABS_API_KEY` ligger i `.env` i repots rot. Spelet läser bara `prompt_playgound/.env`
   (`DEFAULT_DOTENV_PATH`), så rotens `.env` måste läsas också. Miljövariabler vinner som förut. Båda filerna
   är ignorerade av git. Skriv aldrig ut nyckeln, inte heller i felmeddelanden.
3. **Rätt röst till rätt person.** Flytta `voices.json` till `assets/world/`. Slå upp rösten på personens id när
   repliken skickas, inte ur ett sparat `voice_key`, så att gamla sparfiler får de nya rösterna.
   Genererade invånare (`extra_ambient_npcs`, användaren spelar med 1 000) finns inte i `cast`: ta en ur `pool` med rätt
   kön och ålder genom en fast hash av id:t, så att samma person alltid låter likadant. `ages` är
   c under 15 år, y 15–29, m 30–54, o från 55. Svarar tjänsten att rösten inte finns: ta `reserve` och skriv en rad i loggen.
4. **Ljudstyrkan** skiljer 12 dB mellan rösterna. Lägg på `gain_db` och akta för klippning.
5. **Lokalt läge** (Pocket TTS) är kvar med sina tre röster, valda efter kön som nu. Ingen betald röst utan att molnläget är valt.
6. **HUD:en** säger `OPENAI` om rösten (`hud.rs`, `set_npc_voice_backend`). Slut på krediter ska synas där i klartext.
7. **Logga tiden till första ljudet** i `logs.jsonl`. I dag syns den bara i HUD:en, så den går inte att läsa i efterhand.
8. **Prov** mot en låtsasserver. Inget prov får anropa den betalda tjänsten.

### Kalla röster

Första gången kontot använder en röst tar det 5–12 s, därefter 0,1 s. Alla 63 väcktes 2026-12-30.
Omkring fem timmar senare svarade alla 63 på första försöket, efter 0,2 till 1,1 s. Hur länge de håller sig vakna utöver det är
inte prövat. Texten syns direkt även när ljudet dröjer.

**En röst som sover får inte tysta alla andra** (orkestratorn, 2026-12-30). Har första ljudet inte kommit 2,5 s efter
repliken visas den bara som text och nästa i kön hörs. Anropet får gå klart i bakgrunden, så att rösten är vaken till
personens nästa replik. Då står `only read` i loggen.

Rösterna hamnar av sig själva i kontots lista *My Voices*, men tar ingen av de 30 platserna (10 använda före och efter).

## M1: öppna i förväg

Att öppna en anslutning tar ungefär 0,1 s. Öppna den till den spelaren talar med redan när spelaren börjar tala
(`PlayerUtteranceStarted`, `PlayerAttention`), håll den vid liv medan samtalet är varmt och stäng den sedan.
Mål: under 200 ms från färdig replik till första ljudet, i median över minst 20 repliker i ett riktigt spel.

Så är det gjort: simuleringen säger var fjärde sekund vem spelaren talar med (`Tts::prepare`, i `speech_router.rs`), från det
att spelaren börjar tala och så länge samtalet är varmt (30 s efter senaste repliken). `held_lines.rs` håller en anslutning
öppen till den rösten, använder den för alla repliker i samtalet och stänger den tio sekunder efter att ingen har frågat
efter den. Högst tre är öppna samtidigt. En öppen anslutning kostar inga krediter.

## Kostnad

Ungefär 0,2 krediter per tecken. Kontot (Creator) har 121 001 krediter i perioden, och 84 639 var använda efter slutprovet
2026-12-30. Resten räcker till ungefär 165 000 tecken. Provkör med `CATHEDRAL_FAKE_BACKEND=1`.

## Klart när (allt uppfyllt 2026-12-30)

* molnläget talar utan OpenAI:s nyckel för rösterna (visat i koden och på att varje replik i loggen har ett röst-id från ElevenLabs,
  inte i en körning utan nyckeln: språkmodellen och mikrofonen behövde den),
* Renna Tapster, Corin Skell och Ede of the Needle hörs med var sin röst i en körning med `CATHEDRAL_HEADLESS_AUDIO=1`,
  och loggen visar tre olika röst-id,
* loggen visar tiden till första ljudet, med median under 300 ms när rösterna är väckta,
* `cargo test --workspace` är grön.

## Utanför uppdraget

Taligenkänningens reserv `gpt-4o-transcribe` stängs 2027-02-26. Det är en egen uppgift och ingår inte här.
