Status: förslag från 2026-12-30, väntar tills användaren säger till. Inget är byggt.

# Rösterna får regi

Invånarna talar med olika röster sedan 2026-12-30 (`features/implemented/elevenlabs_roster/`), men alltid i samma ton. ElevenLabs v4
Turbo tar regi i hakparentes före texten: `[whispering] Not here.`

- `say` får ett valfritt `how`, till exempel `"whispering"`, `"tired"` eller `"shouting"`. Molnrösten skickar det som `[whispering]`.
- Bara ett fåtal fasta ord, så att modellen inte kan skriva vad som helst i hakparentesen.
- Texten på skärmen och de lokala rösterna visar och läser aldrig regin.
- Den som viskar borde höras kortare väg. Det är en egen fråga, eftersom hörhåll i dag är 20 m för allt tal.

**Prova först:** några repliker med och utan regi, med tre olika röster. Låter det bättre, och blir första ljudet inte senare?
