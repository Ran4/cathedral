Status: 2026-12-31 · Spelet öppnar i staden som klättrar, och den platta finns kvar som val. Bygge 54 är i develop, med stadsportarna, stadsmuren, kyrkans gård och fälten i väster. **Kvar: gatan innanför stadsmuren och husen mitt emot (bygge 55).** Se [bostadskvarteren.md](bostadskvarteren.md).

The current game doesn't exactly look anything like the
inspirational images at lore/inspiration_images - there's
no verticality and there's not as many things and the game is mostly just "the same houses
splattered about with not much interesting between each".

Spend 48+ hours (this is a HUGE feature, even if there isn't that much text in this spec)
making the game more like the inspirational images.
Feel free to change houses as you want.

It's ok if this takes several days to implement.

The parts I really quite like are:

* The bellstand
* The Gradine
* The Eel bridge
* Cinder row (actually having small open sections in the wall).

Split this up into as many subfeatures as you want (you're probably going to want to use
dozens of subagent at the same time).

## Tillägg 2026-12-20 · Stadens terräng

Användaren vill att själva staden stiger från låga kajer genom
kvarter på olika nivåer till en högre katedral. Gator ska växla
mellan uppgång och vila. Behåll i stort nuvarande XZ, gjorda insatser
och Bellfoot som verifierad bas. Helheten får ta cirka 7–15 dagar.

T1A och T1B jämför först mätbara förslag. Stäm av terrängen innan
fler hus, Gradine, mark eller platser kopplas in. Pröva därefter en
första sammanhängande spelbar sträcka i båda riktningarna och bygg
vidare till hela staden med framkomliga, läsbara gator, invånare
och fungerande äldre sparningar. Skilj mål, kandidater och godkänt
utfall åt. Ingen bestämd höjd eller teknik är vald.

## Var arbetet ligger

2026-12-24: bygge 35 (`cff0df0`) finns i develop, med slusshuset (M4A) och församlingen i katedralen. Berättelsen är spelad från början till
slut i den klättrande staden och godkänd. Nät och tabeller är frysta från och med 29, så stadens egna sparningar
ska hålla framöver. Med 1 000 extra invånare är den 1 % långsammare än den platta.
När kvällen och natten hade fått ljus blev den förval (`7e3c956`). Grenarna heter `vertical/*` och arbetskopiorna ligger i
`~/tmp/cathedralbevy/vertikalitet`. Körläget, besluten och varje överlämning mellan sessionerna finns i
`~/tmp/cathedralbevy/underlag/state/opus-orkester` (börja med `ORKESTRATOR.md`).

## Vad det blev: staden som klättrar

Den öppnas av sig själv. Den platta startar man med `CATHEDRAL_CITY=level`, eller med `city: "level"`
i `config.ron`.

**Lika i båda städerna:** stadsplanen, gatorna, husen och deras dörrar, invånarna, platserna
och berättelsen. Gångnätet har samma nodnummer. En ändring i planen, husen eller kollisionen
måste därför hålla i båda.

**Annorlunda i den nya:**

- Marken stiger från under en meter vid River Gate till 30 m vid katedralen.
- Nivåerna hålls uppe av omkring 250 stödmurar, och omkring 80 trappor går mellan dem.
  Vagnarna har egna vägar som är högst omkring 12 % branta.
- Gångnätet är eget och bakas för sig (`scripts/terrain/README.md`). Folk går hälften så
  långt som i den platta staden, för där har nätet luckor.
- En stödmur stoppar händer, gripanden och varor mellan två personer, men inte prat och ljud.
- Ett stånd på Wickmarket står sex meter åt sidan, för den stora trappan kommer ner där.
- Den har egna sparningar, i `saves/terraces`. Den plattas ligger i `saves`. F9 och Esc-menyn säger
  hur man startar den andra staden när det är där en sparning finns.

Simuleringen är platt i båda. Den räknar höjden över gatan, och spelet lyfter det som ritas
(`src/ground.rs`).

### Avviker från beställningen

**Äldre sparningar fungerar bara i den platta staden**, för samma koordinat kan ligga på andra
sidan av en mur i den nya. Där säger spelet hur man startar den platta. Från
och med bygge 29 är murar, gator och gångnät frysta, så att stadens egna sparningar håller.

### Kända brister

- Den korta sidotrappan nära toppen av den övre stora trappan lutade åt sidan upptill och såg vriden ut. Rättat 2026-12-31 ovanpå 56: den slutar
  plant mot ett av den stora trappans steg. Inte sett i spelet.
- Väggarna på de täckta broarna över gränderna (som i Parish Close) var en låda med en utdragen bild av korsvirke. Rättat 2026-12-31 ovanpå
  56: de har stolpar, bjälkar och puts, i färgerna hos huset vid ena änden. Inte sett i spelet.
- Tre saker såg fel ut på håll i 55 och är rättade 2026-12-31 ovanpå 56: burspråken och kranarna på gatan mot Chain Bridge, hörnet på strävan
  vid flodportarna, och linet vid norra muren, som lyste blått i skymningen. Sedda i förhandsbild, inte i spelet.
- Den platta stadens gångnät hade luckor där två gator möts. De är lagade till 58, se "Den platta stadens luckor" i [gangvagarna_bakas_om.md](implemented/gangvagarna_bakas_om.md).
- De flesta av simuleringens prov gick bara på den platta stadens gator. Rättat 2027-01-01 ovanpå 58: de går i båda städerna, och
  ett nytt spelar en hel Highmarket i var och en, mot murar, köer, vagnen och regnet. Så görs det:
  `crates/cathedral-sim/AGENTS.md`. Spelets egna prov är inte genomgångna.
- Proven hittade två fel, rättade samma dag. I den klättrande staden kom Tilman Rue aldrig förbi dockteatern, se
  [074](implemented/2026_12_15_another_session_of_more_ambient_stuff/074_the_thin_ox_puppet_booth.md). I båda var två
  fångar i Stone House törstiga hela dygnet. Inget av det är sett i spelet.
- I den platta staden finns ett trettiotal små fickor (räknat var tredje meter) där man kan stå men inte gå ut till någon gata, till exempel vid
  (217; −225), (238; 201) och (70; −327). Ingen går dit av sig själv. I den klättrande finns ingen.

### Beslut

- 2026-12-22: 30 m, med trappor och stödmurar i stället för jämn lutning. Vid jämn lutning
  hade 147 hus behövt byggas om.
- 2026-12-23: Den platta staden finns kvar som val.
- 2026-12-23: Den platta stadens gångnät lagas inte nu. Det skulle göra användarens sparningar
  oladdbara.
- 2026-12-24: Den klättrande staden är förval, i spelet och i `cathedral-headless`.
