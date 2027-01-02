Status: 2027-01-02 · **Inne i develop** sedan 2027-01-01 17:41. Kvar: spela ett parti i spelet. Bilder i 60:s natt.

# Kvarnspelet på gatan: du gör ett drag, går därifrån, och någon har svarat

Användaren 2027-01-01, om de tolv idéerna: "skriv in det här som en potentiell, eller som en grej att bygga helt enkelt. Inget fusk som sagt." Och om
reglerna: "Jag tänker det är ju roligare om man måste prata med folk och så får de förklara reglerna."

Där The Cut lämnar The Tallage är ett kvarnspel ristat i en sten bakom pollaren. Vita småstenar spelar mot röda tegelbitar, och pjäserna flyttas när ingen
ser på (`features/implemented/2026_12_15_another_session_of_more_ambient_stuff/082_the_board_game_that_moves_without_you.md`). Hittills har man bara kunnat
titta. Nu får spelaren göra ett drag.

## Så känns det

1. Du ställer dig vid stenen. En liten sten ligger rätt för vit, och du kan lägga den.
2. Inget händer. Du väntar, och inget händer då heller.
3. Du går därifrån. När du kommer tillbaka har någon lagt en röd bit.
4. Du lägger en sten till, och någon säger bakom dig att så får man inte göra. Varför? Fråga.
5. Efter några drag undrar du vem du spelar mot. Det går att ta reda på: fråga folk, eller ställ dig på håll och titta.

## Vad användaren har bestämt

* Reglerna får man veta genom att prata med folk. **Ingen skylt och ingen hjälptext förklarar dem.**
* **Inget fusk.** Den som svarar spelar efter samma regler som spelaren, och alla säger samma regler.
* Inga nya personer i rollistan.
* Språkmodellen får läsa reglerna men inga färdiga repliker: "försök inte injicera exakt vad som ska sägas utan låt llm:en läsa reglerna men den ska själv
  försöka förklara spelet" (2027-01-01).

## Reglerna

De vanliga, och bara en uppsättning. Koden och det som folk får veta skrivs på samma ställe, och ett prov ser till att de säger samma sak.

* Nio vita och nio röda. Vit börjar. Man lägger en i taget på en ledig punkt, varannan gång.
* Tre egna i rad längs ett streck är en kvarn. Den som får en kvarn tar en av motståndarens, men inte ur en kvarn om det finns någon annan att ta.
* När alla arton är lagda flyttar man en i taget, längs ett streck till nästa lediga punkt.
* Den som bara har tre kvar får hoppa vart som helst.
* Den som har två kvar, eller inte kan flytta, har förlorat.
* Kommer samma ställning tredje gången har ingen vunnit.

## Handen

Spelaren har alltid de vita.

| Spelaren gör | Det här händer |
|---|---|
| Står inom två meter och tittar på en punkt | Punkten får en svag ring när det är de vitas tur, och raden under siktet säger vad **E** gör |
| E på en ledig punkt | Lägger en vit sten ur högen bredvid |
| E på en egen sten | Lyfter den. E på en ledig punkt lägger ned den, E på samma punkt lägger tillbaka den |
| E på en röd bit | Försöker ta den |
| Håller E mitt på stenen | Sopar rent och börjar om, med vit först |

Raden säger bara vad handen gör, aldrig vad som är tillåtet. Ringen är likadan överallt och avslöjar inget.

**Kartan och lyktan** (`fysisk_karta.md`, `egen_lykta.md`). Med kartan uppe har man inga händer över: raden är borta, E gör inget, och en sten som var lyft ligger
där den låg. Har man lyktan i handen ställs den bredvid stenen när man börjar spela, och lyser på brädet.

**Ett otillåtet drag** går inte igenom. Stenen hamnar där den låg, och spelaren får veta att det inte är ett drag i det här spelet och att folk häromkring kan
berätta hur det går till. Regeln sägs inte.

**Den som får en kvarn** måste ta en röd innan draget är klart. Det sägs inte heller rakt ut: raden säger att draget inte är klart än.

Stenar som inte är lagda ligger i två högar på ena sidan av brädet, och de som är tagna på den andra. Då går det att se hur det står till.

## Den som svarar

* De röda är gatans. Den som råkar vara i närheten och brukar spela går fram till stenen, böjer sig ned och gör ett drag.
* **Aldrig medan spelaren står inom 15 meter.** Kommer spelaren tillbaka innan draget är gjort vänder den andra om, och brädet är orört. Det är samma avstånd
  som brädet har i dag.
* Den som svarar går dit på riktigt, på sina egna ben, och har då varit där. Frågar man säger hen som det är.
* Finns ingen i närheten ligger brädet kvar som det är. Mitt i natten kan det dröja till morgonen.
* Ingen går ifrån ett samtal, en vakt, ett möte eller ett ärende i fallet för spelets skull.

De som brukar spela finns redan i rollistan och är ofta där. Jag räknade i båda städerna vilka som är inom 25 meter från stenen under två dygn:

| Vem | När | Så spelar hen |
|---|---|---|
| Hamel Clove och Dunstan Galt, vid hissen | Morgon och dag | Hamel tänker ett steg längre än Dunstan |
| Osanne Sedge, i pantbanken | Dag och eftermiddag | Som Hamel |
| Hamel Quern, går med tyg | Då och då hela dagen | Ung och snabb |
| Bertran Skell, slaktaren | Förbi flera gånger om dagen | Tålmodig, bland de bästa |
| Rohese Sedge, har specerier vid Tallage och mäter allt exakt | Dag och kväll | Bland de bästa |
| Aubin Wren, gör vågar | Kväll | Bland de bästa |
| Idonea Dunn, stallkarl, och Bertran Rasp, lumpsamlare | Sen kväll och natt | Idonea som Hamel, Bertran Rasp som Dunstan |

Skillnaden är hur många drag framåt de räknar. Alla drag går genom samma kontroll som spelarens.

## Det folk vet

Vem som helst i staden kan reglerna, för det är ett vanligt spel. Det står i deras underlag bara när det behövs, så att det inte kostar något annars:

* när någon nämner spelet, en kvarn, småstenarna eller reglerna,
* när spelaren står vid stenen och personen är nära nog att se den.

Reglerna står där som korta anteckningar, inte som meningar man kan läsa upp. Var hen börjar, hur mycket hen säger och hur, avgör personen själv. Underlaget säger
bara att reglerna är just de här och inga andra, och att den som pratar mer än sextio ord i taget inte hörs (spelet stoppar repliker över 500 tecken).

Den som är nära ser också hur det står på brädet, vems tur det är, vilka som får tas när någon har fått en kvarn, och vad spelaren nyss försökte göra som inte
gick. Vilken regel det bröt mot står inte där. Det får hen komma på själv.

Försöker spelaren göra något som inte går får den närmaste som ser det en chans att säga något, högst en gång i halvminuten. Hen får låta bli.

## När spelaren inte spelar

* Gatans eget parti rullar på som förut, sex ställningar om dagen, och ett nytt varje morgon. Det sparas inte och kostar inget.
* Spelaren tar alltid över de vita där de ligger. Antalet drag vid varje klocka är ändrat så att det alltid är vits tur.
* Den som vill börja från början sopar rent.
* Rör spelaren inte sitt parti på två dygn tar gatan tillbaka stenen.
* När ett parti är slut ligger det kvar tills spelaren har gått. Då sopar någon rent, och vit får börja igen.

Ett parti som spelaren har börjat på sparas med resten av staden.

## Valt av Claude, går att ändra

* Spelaren kan inte spela rött, och inte mot någon som sitter mitt emot.
* Att den som svarar syns gå dit. Alternativet var att pjäserna flyttas av sig själva, men då ljuger folk när de säger att de gjorde det.
* Inga insatser. Det är ett spel om ingenting.
* Inget kartmärke och inget i journalen.

## Så är det byggt

* Reglerna, partiet, motspelaren och vad folk vet: `crates/cathedral-sim/src/merels.rs` och mappen bredvid.
* Brädet, pjäserna, ringen och handen: `src/city/morris.rs` och mappen bredvid.
* I den klättrande staden lutar stenen med The Cut, 4 cm från den ena sidan av brädet till den andra. Brädet, pjäserna och platsen som
  handen pekar på räknas i stenens eget plan (`Flag`), och ett prov mäter varje punkt mot den ritade gatan i båda städerna.
* Gatans sten har 0,03 av vitt i sin bild. Pjäserna är därför mörka för vad de är: en sten sex gånger så ljus som gatan, och teglet
  lika mörkt som den, men rött.
* Texten med reglerna: `[merels]` i `assets/prompts/strings.toml`. Hur man får se allt i en skriptad körning står under `stone` i
  `.claude/rules/CATHEDRAL_DRIVE.md`.
* Inget nytt golv, inget hinder och ingen ny bakning. Sparningar från 59 går inte att ladda i 60.

## Så provas det

* Hela partier spelas av koden mot sig själv, och varje drag kontrolleras av ett eget prov som inte delar kod med reglerna.
* Otillåtna drag prövas ett och ett, och brädet ska vara orört efteråt.
* Gränsen på 15 meter, att den andra vänder om, och att partiet överlever en sparning.
* Någon går fram till stenen från sin vanliga plats, i båda städerna.
* Underlaget är ordagrant detsamma som förut för den som inte har med spelet att göra, och reglerna är ordagrant desamma för alla som får dem.

* Den riktiga språkmodellen förklarar spelet: `cargo run -p cathedral-backends --example merels_told -- --output MAPP` ställer 26 frågor till åtta personer i den
  riktiga staden och skriver ned samtalen. Det kostar omkring två cent. Det behöver `OPENAI_API_KEY`, och `LLM_PROVIDER=openai` där det inte redan är valt.

### Vad språkmodellen sade (2027-01-01, gpt-6-luna)

| | Regler som meningar (bygge 60) | Regler som anteckningar |
|---|---|---|
| Flest ord i rad som var ordagrant ur reglerna | 12 | 6, oftast 1 till 4 |
| Fel förklaring av varför ett drag inte gick | 1 av 5 | 0 av 6 |
| "Förklara hela spelet" | se nedan | förklaras i två eller tre repliker |

* **Felet i bygge 60:** underlaget skickade med hela regeln om att flytta, och den börjar med att man måste lägga alla först. Då sade Osanne Sedge det, fast alla
  redan låg och felet var att inget streck gick dit.
* **Tystnaden:** ombedd att förklara hela spelet på en gång svarade Rohese Sedge med över 500 tecken, spelet stoppade det, och hen försökte fyra gånger till utan
  att höras. Gränsen gäller allt som folk säger, men det är bara här de får veta den.
* Varje svar är läst mot reglerna. I det sista hela varvet, 32 svar, var inget fel om reglerna. Ibland blir ett måste till ett helst, som att man "helst" tar en
  som inte står i en kvarn. Modellen svarar olika varje gång, så ett enstaka fel kan dyka upp.
* Hela provandet kostade 13 cent.

**Kvar:** att se det i spelet.
