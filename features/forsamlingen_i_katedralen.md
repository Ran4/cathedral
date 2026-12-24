Status: 2026-12-24 · Finns i develop (`cff0df0`), i båda städerna, och sparningar från bygge 29 går att spela vidare.
Kvar: tomma, knäppta händer, skyltarna i bildkanten och farten inne i långhuset (F5).

# Församlingen i katedralen

På Bellday kallar klockorna hela staden till The Lanthorn, men kyrkan är tom. De omkring 320 som ber
samtidigt trängs på 38 m² utanför muren, i hörnet vid (−44, −7), för där ligger platsens nod. När insidan
blev klar 2026-12-24 (`features/katedralen.md`, K3) började det synas.

De som ber ska stå inne i mittskeppet, i båda städerna, och **inga sparningar får sluta gälla**.

## Beslut (orkestratorn 2026-12-24)

- Hela mittskeppet används, inte bara mittgången.
- Bitkartan över gångbar mark får bakas om, men bara i långhuset. Allt annat ska vara lika till sista biten.
- En fri gång i mitten, minst 2 m bred. Ingen står i pelare, altare eller dörrblad.
- Klockan 12 går de ut rad för rad under omkring en minut, spridda över portens bredd.
- Bara den man tittar på eller står nära har en namnskylt.
- Den som i ett samtal går till The Lanthorn ska hamna inne, om det är enkelt.

## Varför sparningarna håller

En sparning nekas om `geometry_fingerprint` (`crates/cathedral-sim/src/checkpoint.rs`) har ändrats. Där ingår
nodernas antal och läge, platsernas noder, dörrar, invånarplatser, rum, områden och tak, och i den klättrande
staden även länkar och murar. **Bitkartan ingår inte, och inte heller var koden ställer folk.** Därför:

- Platsen The Lanthorn behåller sin nod (464) utanför muren. Rundorna i en sparning pekar dit och gör det än.
- Koden skickar den som ber till en egen plats inne. Den som står i hörnet i en gammal sparning går in av sig själv.
- Kontrollsummorna före ändringen, lästa ur två sparningar från 2026-12-24, är 1941529049057589207 i den platta
  staden och 12185805165568703594 i den klättrande. Ett prov håller fast dem.

## Så här står de

- 26 rader med 20 i varje, från z 35,3 till 70,3. Raderna har 1,4 m mellan sig, och grannarna 1,07 m.
- Gången är fri 2 m mellan kropparna. De innersta står vid x ±1,45 och de yttersta vid ±11,1.
- Varje invånare har samma plats varje gång, efter sin ordning bland alla 514. De som inte ber lämnar luckor,
  så raderna blir ojämna. Några centimeter hit och dit gör att det inte ser uppställt ut.
- Alla går in genom västporten, längs gången och in bakom sin rad, och tar sista steget framåt. Då står de vända
  mot altaret, och ingen går genom någon annan.
- Vid z 71 slutar raderna, för portens öppna dörrblad står vid x ±5 mellan z 71,6 och 77,3.
- De sju som vänder sig från varandra (`averted_gaze.rs`) står kvar i hörnet ute, för de ritas ut därifrån.
- Mödrarnas stund vid z 32 och de två som sitter vid z 29,6 är orörda. Efter lyftet ställer sig tre av
  mödrarna bland de andra och går ut klockan 12. Den fjärde, prästen, går tillbaka till kapitelhuset.

## Det som följer med

- **Närmaste gatunod inifrån är alltid den vid porten** (`nearest_node`). Annars mäter allt genom väggen: vägar,
  tidsgränser för ärenden, valet av brunn och uppskattningarna i prompten.
- **Hungern:** de flesta är utsvultna klockan 12 och skulle gå hem alla på en gång. De väntar också på sin rad.
- **Vattnet:** den som bär vatten till sitt arbete går inte från bönen för att fylla på, bara när det är slut.
  Hen bär det till sin plats inne.
- **Regnet:** den som är på väg till bönen söker inget annat tak.
- **Prompten:** den som står inne är framme vid The Lanthorn, och den som är på väg in är på väg dit.
- **Vakterna** letar efter den som ber på hens plats inne.

## Delar

- **F1 Bitkartan:** mittskeppet mellan pelarna öppnas i båda städerna, med en jämförelse som visar att alla
  noder, länkar, dörrar, platser och tabeller är lika.
- **F2 Platserna och vägen in:** `round/standing.rs` och `nav/local.rs`. Folkräkningen och vakterna letar inne.
- **F3 Vägen ut:** rad för rad, de närmast porten först.
- **F4 Sparningarna:** prov på kontrollsummorna, prov på att den som stod i hörnet går in, och två riktiga
  sparningar från före ändringen laddade i var sin stad.
- **F5 Mätning och bilder:** farten mäts i långhuset. Bilder från porten, från
  gången och från läktaren, på en Bellday klockan 10:30 och 12:00.

## Namnskyltarna

Förut visades högst 20 namn på en gång: bekanta inom 35 m och främlingar inom 15 m, och bara dem man ser. I
hörnet utanför kyrkan låg de i en hög redan på 18 m. Nu gäller dessutom: **är fler än tolv namn i bild behåller
bara de tre närmaste sina, och den man tittar på eller talar med.** Resten tonas ut, tills högst nio är kvar
(`NameSight::thin_out` i `src/smart_actors/name_sight.rs`). På en vanlig gata är allt som förut.

## Händerna

Den som är inne i långhuset har tomma händer. Varan ligger kvar hos hen och syns igen utanför porten. Det man
räcker fram till någon syns som vanligt. Mödrarnas barn, käpparna och processionens bördor kommer inte ur
fickorna och rörs inte.

Den som står stilla därinne knäpper händerna och böjer huvudet. Gesten hör till figurerna
(`features/figurerna.md`). Vilka det är står i `AtPrayer`, och `follow_nave` i `src/smart_actors/hands.rs` fyller
den med alla som är inne, utom mödrarna medan de har ett barn i famnen.

## Mätt

2026-12-24, före ändringen: de omkring 310 i hörnet utanför kostar omkring 0,5 ms på grafikkortet och inget mätbart
i bildrutans tid (leverans 458). Inne i långhuset är det inte mätt.

## Gränser

- Inga nya noder, och ingen annan mark öppnas. Sidoskeppen, korsmitten och koret är stängda för invånarna.
- Inga nya sparade fält.
- Om de 310 inne kostar mer än 4 ms per bildruta kastar bara de närmaste skugga. Det avgörs av mätningen i F5.
