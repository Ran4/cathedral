Status: 2026-12-29 · Saint Marens kyrka, kyrkogård och benhus finns i develop (42). Eel Bridge finns i develop sedan 43 och står i [M6B](M6B_tanners_alder.md). Maren's Green finns i develop sedan 49, sedd i spelet i båda städerna och mätt till 0,16 ms. Tre kvällslyktor är skrivna till 50. Husen mitt emot rökerierna (steg 3) är skrivna till 51 på `vertical/t10-cut-green`, inte byggda.

# M9A · Saint Marens kyrka, sedan Maren's Green

Specen skrevs 2026-12-19, före terrasserna, och är omskriven 2026-12-24.

**Facit**

* `lore/inspiration_images/places/saint_marens_church/saint_marens_church_001.png`
* `lore/inspiration_images/places/marens_green/marens_green_001.png`

## Vad som gäller

* **Marken.** Torget ligger på 9,0 m i den klättrande staden, kyrkans golv på 9,358 och benhusets på 9,433. Marken stiger åt nordväst till 10,1 m vid kyrkans västra hörn. I den platta staden är allt 0.
* **Fryst:** båda husens grundplan, dörr 670 (benhuset, kant 1) och 731 (kyrkan, kant 9), noderna 386, 480, 524, 525 och 527, ståplatser, stånd, processionens väg och M7A:s sikt längs X −215 från Z −169 till −269.
* **Klockan hördes inte där den syntes.** Tornet stod vid (−158,5, −285,6), men Maren Smallvoice ringer från (−140,5, 17, −275,6). Ljudets plats ligger kvar och klockan flyttas dit.
* **Regnskyddet `saint_marens_porch`** (tio platser vid nod 386) hade inget tak i spelet.

## Steg 1 · Kyrkan och kyrkogården

Grundplanen är 45 × 62 m, för stor för en låg sockenkyrka. Därför står en mindre korskyrka i den, och kyrkogårdens mur följer den frysta linjen. Gångnätet går redan runt den, så ingen går genom gravarna.

| Del | Plats | Mått |
|---|---|---|
| Långhus | X −147,7 till −133,3, Z −236,6 till −275 | takfot 5,3 m, nock 13,6 m |
| Södra armen, gaveln mot torget | gavel vid X −175,5, Z −269,4 till −254,6 | takfot 5,0 m, nock 13,4 m |
| Norra armen med taket över regnskyddet | gavel vid X −106,5, taket vid (−115,5, −254) | takfot 5,0 m, nock 11,7 m |
| Kor | Z −275 till −298,6 | takfot 4,6 m, nock 10,9 m |
| Klockstapel | (−140,5, −275,6), klockan på ljudets höjd | 3,4 m bred, korset vid 23 m |
| Stiglucka | X −176, Z −271,75 | skiffertak på fyra stolpar |
| Kyrkogård | allt inom de gamla väggarna som inte är kyrka | 84 gravar, mur 0,46 m, järnstaket till 1,2 m |
| Benhus | sin gamla plan | raserad mur av natursten mot torget, upp till 8,2 m, med dörr, lykta, skiffertavla och kvast |

* **Dörr 731** sitter i gaveln på sin gamla plats. Den som går in försvinner i ett 1,7 m djupt mörker bakom dörrbladet, så dörren måste ha en vägg runt sig.
* **Väggarna går ut till grundplanens linje** där de möter gatan. I den klättrande staden slutar gatan där, och jorden under husen ligger en dryg meter lägre.
* **Klockan svänger** med slagen när hon ringer för de döda (`bell knell` i drive).
* **Kyrkogården** kan spelaren gå in på genom stigluckan. **Känd begränsning:** ingen annan kan gå dit förrän gångvägarna räknas om, så en vakt som följer efter blir stående vid muren.
* **Solider:** kyrkan räknas som urholkad i `src/city/carved.rs`. Grindens och förstukvistens stolpar står utanför planen och ställs dit efter att gångnätet är räknat, som i `ilvane::stand`.
* **Den öppna graven** (i 49): söder om koret finns en grav som är 85 cm djup, med jordhög och två högar torv (`src/city/maren/grave.rs`). Spaden i högen är borta från 50, för dödgrävaren och kyrkvaktmästaren har varsin i händerna. I den platta staden är markens yta delad runt hålet. I den klättrande ligger jorden en meter ner, så djupare får den inte bli. Spelaren stoppas vid kanten.
* **Liggande gravhällar** ritas med stigen (till 50), som får tillbaka ljuset i skuggan och i mörkret. I murens nät var de 6 av 255 klockan 20, mot gräsets 20.
* **Två gallerier** som låg osynliga inne i det gamla huset byggs inte längre.
* **Regnet** faller på kyrkogården och inte på dem som står vid norra porten eller i stigluckan (`src/weather/cover.rs`, leverans 625 och 635). Ändras kyrkans rutor, porten eller grinden måste samma tal ändras där.
* **Kod:** `src/city/maren.rs` och `src/city/maren/`. Stenen är Ilvanes och teglet stadens, så inga nya texturer behövs.

## Steg 2 · Maren's Green

**I dag** är torget 76 × 75 m bar mark med tolv stånd, fyra rökställ (två stolpar och en bjälke) och nästan inga hus. Loren har en trång
marknad under höga hus.

### Vad som är fryst

* **Bron, dess trappa och skyltfönstret mot den** (M6B), benhuset och kyrkan. Inget nytt står framför dem.
* **Noderna** 7, 480, 607, 255–260, 527, 528, 586 och 587 med sina vägar i båda städerna, och The Cut som vagnväg.
* **Säljarnas platser** (X; Z): sill (−210; −254), ål (−217; −257), varor (−221,5; −251,5) och örter (−217,5; −245,5). Säljaren står på
  punkten och kunderna inom 3 m på sidan mot nod 480.
* **De tolv stånden**, regnskydden, korpens plats och hundens.
* **M7A:s sikt** längs X −215 från Z −169 till −269.

### Vad som byggs

Mått i planen (X; Z). Bron och kyrkan ligger åt var sitt håll, så lorens bild med båda i samma vy går inte att få. Vyn som avgör ser från
örtståndet mot bron.

| Del | Plats | Mått |
|---|---|---|
| Fiskhallen med tre loft över | X −238 till −222, Z −241 till −231 | takfot 9,0–11,4 m, nock 12–15 m, utkragad 1,6 m |
| Rökerierna bakom hallen | X −233,4 till −222, Z −231 till −221 | takfot 4,7 m, nock 8,3 m, två rökhuvar |
| Porten till `named_moorings_3` | östra väggen, 24 m från norra hörnet | 4,7 × 4,3 m, rum 8,2 × 8,4 m, loft med gavel och lyftbom över |
| Sju rökställ | tre av planens fyra, två nya, och två rader under taken | egen glöd och rök |
| Brädtak på stolpar | (−222; −252) | 3,5 × 3,5 m, där varorna säljs |
| Löst gods | 60 saker | bord med fisk, korgar, lårar, tunnor, handkärror, en lastad vagn |

* **Fiskhallen** står i loren ("the stall by the fish-hall steps", "the smoke-sheds behind the fish hall") men inte i planen. Den är nya hus på
  bar mark. Trappstegen vetter mot Gudes örtstånd.
* **Den öppna ladan** i loren är magasinets port. Loren kallar den "the open gate of the Alder Moorings warehouse yard".
* **Spelaren kan gå in** i hallen och i magasinet. Ingen annan kan det förrän gångnäten bakas om.
* **Höjder.** Torget är plant, 9,0 m i den klättrande staden, så båda städerna får samma form. Magasinets golv ligger 25 cm lägre.
* **Verktyg:** `scripts/green/`, som lånar gatornas snickare och murare i `scripts/tally/`. Inga nya materialsorter och inga nya bilder.

### Så är det byggt

* `scripts/green/form.py` gör formen, `write.py` räknar skuggan och skriver `assets/places/green.bin` och `green.tsv`, och `src/city/green.rs` ställer
  upp det. Samma format och samma material som Tally Bridge och gatorna.
* **59 900 trianglar** på nära håll, och provets tak är 60 000. Nockarna ligger nere i sina tak sedan 52 (`seated_ridge` i `scripts/tally/frame.py`), så att ingen himmel syns genom pannorna. Från 120 m tar `afar.rs` över, och det som är utställt på torget försvinner i diset vid 125–145 m.
* Tre av planens rökställ (`maren_fixture_02`–`04`) ritas inte längre, för det står nya med fisk på samma platser.
* Rök går på dagen från rökställen, hallen, rökerierna och tre skorstenar. Två eldar och fyra ljus, utan skuggor.
* **Tre lyktor brinner bara på kvällen** (till 50): under fiskhallens hörn, vid det första facket i rökerierna och på bjälken över magasinets port. De tänds och släcks
  med Wickmarkets (`wickmarket::lantern`) och har samma glas. Raderna heter `evening` i `green.tsv`.
* `CATHEDRAL_NO_GREEN=1` ritar inget av det, för att mäta farten.

### Känd begränsning

* **Husen står på mark som nätet kallar gångbar.** Ingen av nätets vägar eller ståplatser rör dem, men den som lämnar vägen, till exempel för att
  prata med spelaren, kan gå rakt igenom. Det rättas i den andra bakningen (`../gangvagarna_bakas_om.md`).

## Steg 3 · Husen mitt emot rökerierna

**Skrivet till 51 den 2026-12-29, inte byggt.** Orkestratorn sade ja till formen och till de sex hindren. Punkt 13 i bilds promenad (954): från
torget såg man en rad grå stenhus med små fönster bredvid det nya rökeriet. Gren `vertical/t10-cut-green`.

| Hus | Vem | Vad |
|---|---|---|
| `omb_f0020`, lager | ingen bor där | **Rökeriernas förråd.** Två lofter i det långa taket mot torget, med ålkorgar i en lyftbom och nät på tork. Al till röken i trave längs väggen, huggkubb och yxa, ålkupor under takfoten. **Gaveln mot The Cut** är med på Tallys gata vid Old Sluice (`SLUICE`), som tog hela raden |
| `omb_i0389`, bostad | Idonea Tarn, bänkare för Reed Ward, för ett tunnbinderis böcker | **Ett skrivloft** på gaveln mot Eel Bridge: tak på två stolpar, pulpet med boken, räknestickor i rad. Under det tunnband i fem storlekar, en svart tavla med streck och två obetalda fat. Bänkarens duk hänger på framsidan, som hos de två på The Cut |
| `omb_f0165`, industri | ingen bor där | torkloft med hudar bakom ställbara bräder. På andra sidan huset ligger Tanners' Slip |
| `omb_f0166`, lager | ingen bor där | vanlig front med en bal i bommen |

* **Idoneas tre stakar** över dörren (`reed_poles.rs`) är kvar, och fronten lämnar plats åt dem.
* **Det hon vet men inte säger** om bärarna på Maren's Slip (`the_dry_boatmen.md`) syns inte. Inga skottkärror står hos henne.
* **Tanners' utbyggnader** på andra sidan av `omb_f0165` och `omb_f0166` är orörda.
* **Form:** raderna `REEDS` och `STORES` i `scripts/tally/streets.py`, och `scripts/tally/stores.py`. Filerna blir `cut_by_the_green` och `green_stores`.
* **Trianglar:** 14 870 nära i vardera staden och 413 på håll, från 95 m. Gaveln på `omb_f0020` räknas till Tallys gata.
* **Nytt på marken,** som `later` till den andra bakningen: tre vedtravar, huggkubben och två fat. Minst 0,22 m fritt till en ståplats.
* **Två lyktor,** på en stång över den stora vedtraven och under skrivloftets tak.

## Vedtravarna vid dörrarna

**Skrivet till 52 den 2026-12-29, inte byggt.** Bild (1060): travarna var mörkgrå och släta, som plast. De hör inte till någon gatas fil, utan
staden sätter ut dem vid 248 dörrar (`build_street_props_for` i `src/city/mod.rs`), så alla gator får de nya på en gång.

* **Formen** är `src/city/firewood.rs`: ek kluven i fjärdedelar, halvmeterslång, fem rader med de sågade ändarna mot gatan. Ett och annat runt
  trä ligger emellan. Ingen trave är lik en annan, och av översta raden är två till fem fack kvar.
* **Virket** är stadens vanliga (`ombreval_timber.png`). Dess mörka springor blir barkens kant på ändträt, fårorna i barken och ådringen på
  klyvytorna. Inget nytt material, ingen ny bild.
* **Det som andra trän döljer ritas inte.** 156 till 176 trianglar per trave, förut 168, och i hela staden 40 904 mot 41 664.
* **Platsen är densamma,** 1,05 × 0,53 m och 0,7 m hög. Travarna stoppar ingen, som förut.

## Vad som skulle fälla det

* Något fast under 2,5 m som stänger en gånglinje eller en plats där någon står, i någon av städerna.
* Klockan man ser och ljudet på olika platser.
* Mer än 0,2 ms per bildruta på platsen.
* Pölar som speglar sig ljusblå. De ska vara få och mörka.
