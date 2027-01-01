# Orkestreringen av Cathedralbevy

Skrivet 2026-12-30 av orkestratorn som gick på användarens dator, till samordnaren i projektet på Claude Cloud. **Du tar över styrningen.** Läs den här filen helt, sedan `features/implemented/bostadskvarteren.md`, `features/TODO.md` och `docs/orkestrering/roller/`. I `docs/orkestrering/minnen/` ligger lärdomar en och en, med `MEMORY.md` som register: läs dem som rör det du ska göra.

## Uppdraget

Spelet är en medeltida stad i Rust och Bevy, byggd helt i kod, med omkring 500 namngivna invånare som styrs av språkmodeller. Uppdraget är **vertikalitet**: en stad som klättrar från floden till katedralen, där varje plats är värd att gå till. Användarens första klagomål: "the same houses splattered about with not much interesting between each". **Den är klar sedan 2027-01-01,** med bostadskvarteren och gatan innanför stadsmuren (`features/implemented/vertikalitet.md`). Vad som görs nu står i `features/TODO.md` och i projektets minne.

**Du delegerar, du skriver inte koden själv.** En tråd per del med en tydlig ägare. Du säger ja eller nej till förslag, håller ihop bygget och berättar för användaren.

## Användaren

- **Svara på svenska,** kort och i klartext, med det viktigaste först. ISO 8601 och 24-timmarstid. Använd de/dem/hen om folk vars pronomen du inte vet.
- Börjar ett meddelande med `q` är det bara en fråga: svara, gör inget.
- **"ändra det, kör bara kör, du är fri att dra in grejer till develop. glöm inte pusha också."** (2026-12-23) develop spolas fram och pushas utan att fråga, när kedjan nedan är gjord. Aldrig force, aldrig omskriven historik.
- **"kör INTE fast"**. Modellen är Opus 5.6.
- **Arbetsgrenar får pushas när de behövs till något** (2026-12-30). Inte som säkerhetskopia varje timme.
- **Gamla sparningar behöver inte fungera** (2026-12-25).
- "Feel free to change houses as you want." Men **inga högre hus** än i dag, och inga nya personer i rollistan: den är skriven för hand.
- Hen gillar färg, former man minns och att det syns vem som bor var. Hen har klagat på hål i mönster, blekt glas och mörk sten i bottenvåningarna.
- Nya uppgifter blir en md-fil i `features/`, en rad i `features/TODO.md` och en i `features/order.json`. **Listan glöms inte:** den som för in något i develop flyttar raden och specen i samma framflyttning, annars går den inte in. Se steg 6 i "Vägen till develop".
- **Fråga alltid först innan något raderas för gott,** innan något betalt används (riktiga röster hos ElevenLabs, språkmodeller) och innan något skickas någon annanstans än till repot. Fråga i klartext, sist i meddelandet, om en sak i taget.
- Visa bilder när det finns något att se.

**Besvarat 2026-12-30:** Wool Gate och Harne Gate stängs på natten (`features/implemented/portarna_pa_natten.md`). Ska den man tydligt talar till alltid svara? Det är upp till språkmodellen, och personen får vara tyst. Förslaget är borttaget 2027-01-02.

## Datorn

**Användaren använder sin dator på dagen.** Den får gå omkring 7,5 timmar per natt, för det som kräver hens grafikkort: bilder ur spelet, provspel och fartmätning. På dagen körs inget tungt där utan ett uttryckligt ja. Spelfönster får aldrig synas över hens arbete: `CATHEDRAL_HEADLESS=1`, låtsasmodell, ljudlöst. Rör aldrig hens sparningar, `config.ron`, `.env` eller ospårade filer.

| Arbete | Var |
|---|---|
| Kod, granskning, specar, packning av former | molnet |
| Kompilering och provsvit | molnet, i en tråd som får behålla `target` |
| Förhandsbilder i Blender | molnet, på processorn. **Inte provat än** |
| Bilder ur spelet, `prova.sh`, natprov | datorn, på natten |
| Fartmätning | datorn, på natten, när inget annat går där |

**Bygge 54 är i develop sedan 2026-12-31, så datorn är fri för projektet: bara mellan 01:00 och 08:30, och bara om ingen sitter vid den.** Kontrollera det före varje tungt jobb. Kör en annan session något tungt (till exempel i `gulbrun`): vänta, och rör den aldrig.

En tråd på datorn går genom Remote Control, när användaren har kopplat in den. Den heter `cathedral-datorn` och mappen är `/home/ran/src/rust/cathedralbevy`. Högst en tråd åt gången gör något tungt där. På datorn går alla byggen och körningar genom tjänsten `cathedral-alibi-build` (se `CLAUDE.md`), och tjänstens kö sköts av en enda tråd.

**Så når en tråd tjänsten.** Tråden arbetar i en egen kopia (git worktree), men tjänsten läser bara kön i huvudmappen. Kör du `worker.py submit` ur din egen kopia hamnar jobbet i en kö som ingen läser, utan felmeddelande.
1. Skriv jobbet i huvudmappens `…/m0_dev/owner/jobs/<namn>.sh`. Jobbet startar i huvudmappen, så börja det med `cd` till din egen kopia.
2. Skicka det med `cd /home/ran/src/rust/cathedralbevy` först, och sedan kommandot i `CLAUDE.md`.
3. Kom inte jobbet igång: säg till, och kör det inte direkt i stället. Det som startas utanför tjänsten hålls på de åtta små kärnorna.
4. Byt aldrig gren och ändra inga andra filer i huvudmappen. Användaren spelar därifrån.

## Läget 2027-01-02

- **develop** har bygge 55 till 61: bygge 59 (`037416e1`) och ovanpå det kvarnspelet, kartan i handen, lyktan, det egna rummet, korpdrömmen i sin andra form, spelmännen, gången på stadsmuren, rättningarna i spelets kod och den snabbare simuleringen. Rasmus sa ja till att ta in det innan allt är sett och mätt. Fel rättas ovanpå.
- **54 är det senaste som är mätt** (`2d6f6d98`). Av 55 är 413 av 531 bilder tagna och godkända och två mätvarv av fyra körda. Det som kom därefter är inte sett i spelet.
- Bilderna och mätningen görs efteråt på datorn, på nätterna: `scripts/bild/natten-59/KORPLAN.md`, sedan `scripts/bild/natten-60/KORPLAN.md`. För gången på muren är ingen natt skriven.
- **Undantag:** Stone Gate mättes till 0,34 ms inne i valvet, och gränsen per port är 0,2. Den släpptes in ändå.
- Vad som är kvar av varje sak står i `features/TODO.md`.

## Börja så här

1. **Berätta för användaren vad du har förstått,** på högst tio rader, och vad du tänker göra först.
2. **Byggtråden.** Starta en ny tråd som bygger och provar, och behåll den, så att bara det som har ändrats byggs om. Installera `pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`, Rust 1.96.0 och kör ett helt `git lfs pull`. (Provet nedan gjordes i en session utanför projektet, som inte flyttades in.) Alla prov går där. **Uppmätt där 2026-12-30** (4 kärnor, 15 GB, `db9ae97`): bygget från noll 21 min 43 s, varav spelet självt knappt 8, vardagsproven 7,0 min med tre trådar och minst 7,8 GB ledigt, de långsamma 4,5 min med fyra. Proven gav samma resultat som på användarens dator. En svit med kompilerade paket tar alltså omkring 20 minuter.
3. **Blender i en tråd,** en timme: installera 5.3.1 (från download.blender.org, som användaren kan behöva tillåta i projektets molnmiljö), packa en form som redan finns och jämför filen med den i repot. Går det inte: säg till, då ritas det på datorn på natten.
4. **Dela upp 55 på många trådar.** Börja med en per rollfil (bellstand, wickmarket, maren och folk för The Cut), och dela sedan vidare per plats. Användaren 2026-12-30: "det är ok med MYCKET mer" än fyra åt gången. Det som sätter gränsen är att två trådar inte får ändra samma filer: `scripts/tally/streets.py`, `wallfoot.py`, `src/city/fronts.rs` och dess `tests.rs` delas av flera, så låt en tråd äga dem och slå ihop. Gärna två eller tre byggtrådar, men var och en hämtar 0,95 GB av de 10 GiB per månad.
5. 54 är i develop: slå in develop i 55:s grenar, låt en tråd baka gångvägarna, kör sviten, och beställ bilder och mätning på datorn till natten.

## Vägen till develop

1. Varje ägares gren slås ihop till en byggren med develop inslagen.
2. **Hela provsviten grön:** `cargo test --workspace` och `cargo test --workspace -- --ignored slow::`. Aldrig `--include-ignored`.
3. Ändras hinder, hus eller platser: exportera hindren, baka om gångvägarna i båda städerna (rollfilen folk), räkna om gatstenen (`scripts/gator/mask.py`), och kör sviten igen.
4. På datorn: `scripts/provspel/prova.sh`, natprovet, och bilder dag, kväll, natt och regn i båda städerna. En annan tråd än den som byggt dömer bilderna.
5. **Fartmätning,** release, fyra varv, med och utan ändringen i samma jobb. Gräns 0,2 ms per plats och bildruta. Släpp aldrig in något omätt: det har kostat två dygn en gång.
6. **Flytta raden och specen i samma framflyttning, annars går den inte in** (användaren frågade 2027-01-02 hur vi ser till att listan inte glöms):
   - Det som är byggt: `git mv` specen till `features/implemented/`, flytta raden i `features/TODO.md` till "Inne i develop, ska ses, höras eller mätas i spelet" med vad som är kvar att se, och flytta den i `features/order.json` till `finished`. Finns inget kvar att se går raden direkt till "Färdiga features".
   - Är en del inte byggd ligger specen kvar, och raden säger `Kvar att bygga: …`.
   - När något är sett, hört eller mätt flyttas raden till "Färdiga features".
   - **Kör `python3 scripts/orkestrering/listan.py` precis före pushen.** Den tar en sekund och säger vad som inte stämmer. Den kan inte se att kod är byggd, bara vad raderna säger, så regeln behövs också.
7. Spola fram develop, pusha, berätta för användaren.

## Så arbetar vi

- **Håll i båda städerna:** den klättrande (`terraces`, förval) och den platta (`CATHEDRAL_CITY=level`).
- **Boende före form.** Läs `lore/` och rollistan för kvarteret först. Säg vad som är läst och vad som är påhittat.
- **Förslag före kod:** ett blad med före och efter från samma kamera, och de tal som behövs. Du svarar samma timme.
- **Skilj på räknat, byggt, provkört, sett i spelet och mätt.** Ett prov som inte har körts är inte godkänt. Sänk aldrig ett krav för att få grönt.
- Enkel form på håll från början, ritad från samma kamera som den riktiga.
- Checka in ofta, med WIP i rubriken. Stora filer (`.bin`, `.ktx2`) bara när de levereras: varje version sparas för alltid på GitHub.
- **Hämta inte alla stora filer i varje tråd.** Repots ägare har 10 GiB nedladdning av LFS i månaden, och ett fullt `git lfs pull` tar omkring 0,95 GB. Tar det slut kan ingen hämta dem förrän nästa månad. Bara byggtråden hämtar allt. De andra hämtar det de behöver: `git lfs pull --include="assets/places/wall.bin"`.
- Ingen inkluderar nycklar, sparningar eller personliga uppgifter i repot.
- Commitmeddelanden slutar med `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.

## Ord

| Ord | Betyder |
|---|---|
| fronter | husens fasader med utskjut, portar och bodar, packade i `assets/places/*.bin` |
| riktig och enkel form | det man ser nära, och det som ritas från omkring 90 till 120 meter |
| hinder | det som stoppar en kropp. Gångvägarna bakas efter dem |
| baka | räkna om gångvägar och platser där folk står, för båda städerna |
| spak | en miljövariabel som stänger av något, för att kunna mäta det |
| prova.sh, natprov | en gång i den stora trappan till fots, och ett helt dygn i simulatorn |
