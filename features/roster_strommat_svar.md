Status: förslag från 2026-12-30, väntar tills användaren säger till. Inget är byggt.

# Rösten börjar medan svaret skrivs

I dag väntar rösten tills språkmodellen har skrivit hela svaret. ElevenLabs v4 Turbo kan ta emot texten bit för bit och tala under
tiden.

**Vad det kan ge:** rösterna är inte längre det långsamma. I slutprovet 2026-12-30 kom första ljudet 98 ms efter färdig
replik, men de skrivna frågorna fick röst efter 2,6 s i median. Resten är nästan bara språkmodellen. Prov med 20 ord i sekunden
gav ljud efter 0,5 s.

**Mät först:** hur länge modellen väntar före sitt första ord, och hur länge den sedan skriver. Är det mesta väntan före första
ordet hjälper det här inte.

**Det svåra:** ett svar är flera handlingar och prövas som helhet i dag. En replik som redan låter går inte att ta tillbaka.
`features/quicker_response_improvements.md` beskriver två sätt, under *Streaming LLM output into TTS*. Börja med det säkra: skicka
en hel `say` så fort den raden är färdig.
