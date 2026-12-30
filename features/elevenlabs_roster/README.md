Status: M0 och M1 är skrivna på `vertical/t11-roster` (2026-12-30), inte byggda eller provade än. M0 ska vara i
develop före 2027-01-06. M2 och M3 är förslag som användaren inte har beställt.

# Röster från ElevenLabs

Användaren beslutade 2026-12-30: invånarnas röster i molnet ska komma från **ElevenLabs v4 Turbo**
(`eleven_v4_turbo`), och olika personer ska ha olika röster. Hen vill inte välja röster själv, vill
främst ha de permanenta och vill **inte** att de 30 egna röstplatserna på kontot används.
sven, conny och ilse behöver inte låta som förut.

**Det brådskar:** OpenAI stänger `tts-1`, som spelet använder nu, den 6 januari 2027
(<https://developers.openai.com/api/docs/deprecations>). Därefter blir replikerna bara text i molnläget.

## Varför

| Mätt från användarens dator, sex repliker två gånger | v4 Turbo | `tts-1` |
|---|---|---|
| Till första ljudet, median (öppen anslutning) | 101 ms | 1 486 ms |
| Sämst | 287 ms | 3 250 ms |

I dag delar 1 519 personer på tre röster, och alla kvinnor har samma (`default_voice_key` i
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
Tre röster var fortfarande snabba efter ungefär 13 minuter. Längre än så är inte prövat, så kör `wake_voices.py` innan M0 lämnas
och se i loggen om någon har somnat. Texten ska synas direkt även när ljudet dröjer.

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

Proven drog ungefär 0,2 krediter per tecken. Kontot (Creator) har 121 001 krediter i perioden och 82 653 var använda
2026-12-30, så resten räcker till ungefär 190 000 tecken. Provkör med `CATHEDRAL_FAKE_BACKEND=1`
och ta riktiga röster bara i det sista provet.

## Klart när

* molnläget talar utan OpenAI:s nyckel för rösterna,
* Renna Tapster, Corin Skell och Ede of the Needle hörs med var sin röst i en körning med `CATHEDRAL_HEADLESS_AUDIO=1`,
  och loggen visar tre olika röst-id,
* loggen visar tiden till första ljudet, med median under 300 ms när rösterna är väckta,
* `cargo test --workspace` är grön.

## Förslag, inte beställda

* **M2, regi:** låt `say` ta ett valfritt `how` ("whispering", "tired") som skickas som `[whispering]` före texten.
* **M3, strömma språkmodellens svar** till rösten medan det skrivs. Provat med 20 ord i sekunden: ljudet börjar efter 0,5 s.
  Mät först hur länge språkmodellen väntar före första ordet, för svaren till spelaren tog 3,2 s i median.

Taligenkänningens reserv `gpt-4o-transcribe` stängs 2027-02-26. Det är en egen uppgift och ingår inte här.
