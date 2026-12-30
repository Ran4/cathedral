# Ingen står i någon annan

Status: 2026-12-30 · **I develop sedan 52.** Riktiga köer, en plats per person, och ett steg åt sidan. På ett helt dygn står folk i varandra i sammanlagt 124 s i den platta staden och 56 s i den klättrande, mot 2 304 s i den platta före rättningarna.

## Problemet

Bild såg två personer i varandra klockan 10:49. Räknat ur spåren från bygge 50 (34 klocktimmar, båda
städerna) stod två stilla närmare än 60 cm omkring 3 300 gånger, 460 av 510 personer var med om det, och
det längsta varade en halvtimme på spelets klocka gånger tio. Med 1 000 extra blir det lika mycket: de
extra har platser som är reserverade för dem. Det var rollistan som stod i varandra, av fyra skäl:

1. **Vid stånden** gick alla köpare till samma punkt, köade där och åt där. Klockan sju stod 24 i en
   punkt vid matståndet på Wickmarket.
2. **Säljarna** hade ingen egen plats, så de stod tillsammans på torgets nod.
3. **I regn** gick alla till samma punkt under de små taken vid brunnarna.
4. **Egna platser** valdes av var och en för sig, så två kunde få nästan samma.

## Reglerna

- **Köer.** Varje stånd har en kö som är lagd i förväg (`round/stand_table.rs`), 70 cm mellan var och en,
  en rad eller en båge från disken. Den håller sig 80 cm från gatans mitt och 1,6 m från vagnarnas spår.
  Averils brödkö är som förut (`round/bread_line.rs`). Den som har handlat äter bredvid, inte i någon.
- **Säljaren** står bakom sin disk medan ståndet är öppet, och annars så nära den som posten tillåter. De
  två kockarna rör sig som förut mellan elden och gästerna, men ställer sig aldrig i någon. En säljare som
  blir tilltalad på väg till disken stannar och svarar, som andra på väg till sin post.
- **Full kö.** Den som inte skulle få plats, när alla som redan är på väg har kommit fram, väljer ett annat
  stånd eller äter hemma.
- **Egna platser** delas ut en gång, när staden börjar (`share_out_places` i `round/standing.rs`): först den
  som inte får gå längre än ett steg, sedan efter id, och aldrig närmare än 60 cm från en annans plats.
  De sparas i spelet och är desamma varje dag. Får någon en ny post får de en plats där.
  På Wickmarket och the Tallage räcker marken inte inom 5 m, så de sista står upp till 9 m ut på torget
  och räknas som framme där.
- **Är platsen tagen just då** ställer sig den som kommer bredvid, på det håll de kommer från. Det gäller
  också vid brunnar, under tak i regn, framför hemdörren på dagen och hos dem som arbetar vid någon annans
  dörr, som Averil vid Ansels ugn.
- **Den som ändå märker att hen står i någon** tar ett steg åt sidan, och den andra står kvar
  (`step_out_of`). Så skiljs de åt som vaknar vid samma dörr. Steget håller Giles tre meter.
- **Ingen strosar till en punkt där någon redan står.** Den som inte har en namngiven plats går alltid till
  närmaste gatunod, och där möttes de annars om och om igen.
- På natten räknas inte den som är hemma: spelet ritar dem inomhus.

## Prov

- `there_is_a_line_at_every_stall` och `the_cast_stand_apart_at_their_posts` i `round/city_tests.rs`.
- `slow::nobody_stands_in_anybody_all_day` räknar i båda städerna, ett helt dygn, hur länge två står stilla
  närmare än 60 cm. `slow::without_the_rule_they_stand_in_each_other` är motfallet med reglerna av
  (`Round::stand_in_each_other`).

## När något flyttas

Flyttas ett stånd, en gata eller något som står i vägen säger `there_is_a_line_at_every_stall` ifrån. Lägg
om kön i `LINES`.