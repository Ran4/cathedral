# /// script
# requires-python = ">=3.11"
# dependencies = ["websockets>=15", "numpy"]
# ///
"""The same line with and without a direction, in three voices, as the game asks for it.

  uv run --no-project features/implemented/roster_regi/ljudprov.py OUT [--say-it]

Without --say-it nothing is sent and the cost is only counted. It costs credits, so it never asks twice
for a file that is already there, and stops before it has sent more than MOST characters.
"""
import asyncio, base64, json, os, pathlib, sys, time, wave

import numpy as np
import websockets

URL = "wss://api.elevenlabs.io/v1/text-to-dialogue/stream-input?model_id=eleven_v4_turbo&output_format=pcm_24000"
POOL = json.loads((pathlib.Path(__file__).parents[3] / "assets/world/voices.json").read_text())["pool"]
MOST = 200
# The first line of each voice only wakes it, so that neither of the two after it pays for that.
LINES = [
    ("emmaline", "whispering", "Not here. They listen."),
    ("sterling", "tired", "Go home. I am done."),
    ("poppy", "shouting", "Fresh bread! Fresh bread!"),
]
WAKE = "Aye."


def texts(how, text):
    return [("vaknar", WAKE), ("utan", text), ("med", f"[{how}] {text}")]


def keep(path, pcm, gain_db):
    """At the loudness the game gives this voice, clipped where the game would bend it."""
    sound = np.frombuffer(pcm[: len(pcm) // 2 * 2], "<i2").astype(float) * 10 ** (gain_db / 20)
    with wave.open(str(path), "wb") as out:
        out.setnchannels(1), out.setsampwidth(2), out.setframerate(24_000)
        out.writeframes(np.clip(sound, -32768, 32767).astype("<i2").tobytes())


async def say(voice, text):
    header = {"xi-api-key": os.environ["ELEVENLABS_API_KEY"]}
    voice_id, pcm, first = voice["voice_id"], b"", None
    async with websockets.connect(URL, additional_headers=header, max_size=None) as line:
        await line.send(json.dumps({"voices": [voice_id]}))
        said = time.monotonic()
        await line.send(json.dumps({"inputs": [{"text": text + " ", "voice_id": voice_id, "new_turn": True}]}))
        await line.send(json.dumps({"flush": True}))
        while True:
            got = json.loads(await asyncio.wait_for(line.recv(), 20))
            if got.get("error"):
                raise SystemExit(f"refused: {got['error']}: {got.get('message')}")
            if got.get("audio"):
                first = first or time.monotonic() - said
                pcm += base64.b64decode(got["audio"])
            if got.get("is_final_audio_for_turn") or got.get("is_final"):
                return pcm, first


async def main(out, pay):
    out.mkdir(parents=True, exist_ok=True)
    sent, rows = 0, []
    for voice, how, text in LINES:
        for name, words in texts(how, text):
            path = out / f"{how}-{voice}-{name}.wav"
            if path.exists():
                continue
            sent += len(words)
            if sent > MOST:
                raise SystemExit(f"stopped before {path.name}: {sent} characters")
            if not pay:
                print(len(words), words)
                continue
            pcm, first = await say(POOL[voice], words)
            keep(path, pcm, POOL[voice]["gain_db"])
            rows.append({"file": path.name, "text": words, "first_sound_ms": round(first * 1000), "seconds": len(pcm) / 48_000})
            print(rows[-1], flush=True)
            (out / "svar.json").write_text(json.dumps(rows, indent=1, ensure_ascii=False))
    print("characters:", sent)


asyncio.run(main(pathlib.Path(sys.argv[1]), "--say-it" in sys.argv))
