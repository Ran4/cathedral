# /// script
# requires-python = ">=3.11"
# dependencies = ["httpx","websockets>=15"]
# ///
"""Calls every voice in voices.json once, since the first call of a voice takes 5-12 s and the rest 0.1 s.

Costs about 600 credits. It saves the voices in the account's "My Voices" (no custom slots).
Run from the repo root:
  uv run --no-project --env-file .env features/elevenlabs_roster/wake_voices.py features/elevenlabs_roster/voices.json OUTDIR
"""
import asyncio, array, base64, json, math, os, sys, time, wave, statistics as st, httpx, websockets
EK=os.environ["ELEVENLABS_API_KEY"]; V=json.load(open(sys.argv[1]))["pool"]; OUT=sys.argv[2]; os.makedirs(OUT,exist_ok=True)
URI="wss://api.elevenlabs.io/v1/text-to-dialogue/stream-input?model_id=eleven_v4_turbo&output_format=pcm_24000"
LINE={"c":"Penny a message, two if it climbs stairs.","y":"I have not seen him since the bell rang.","m":"Sit down, then, and tell me the whole of it.","o":"I am too old to hurry on your account."}
now=lambda:time.perf_counter()*1000; sem=asyncio.Semaphore(6)
async def say(k,p,flush=False,save=True):
    async with sem:
        text=LINE[p["ages"][-1]]; kinds=[]
        try:
            async with websockets.connect(URI,additional_headers={"xi-api-key":EK},max_size=None) as ws:
                await ws.send(json.dumps({"voices":[p["voice_id"]]}))
                s=now(); await ws.send(json.dumps({"inputs":[{"text":text+" ","voice_id":p["voice_id"],"new_turn":True}]}))
                await ws.send(json.dumps({"flush":True} if flush else {"close_socket":True}))
                pcm=b"";f=None;last=None;end=None
                while True:
                    try: m=json.loads(await asyncio.wait_for(ws.recv(),30 if f is None else 4))
                    except asyncio.TimeoutError: end="timeout"; break
                    except websockets.ConnectionClosed as e: end="stangd"; break
                    if m.get("error"): return k,None,f"{m.get('error')}: {str(m.get('message'))[:120]}",None,None
                    if m.get("audio"): f=f or now(); last=now(); pcm+=base64.b64decode(m["audio"])
                    x=[q for q in m if q.startswith("is_final") and m[q]]
                    if x: kinds+=x; end=x[0]; break
        except Exception as e: return k,None,type(e).__name__+" "+str(e)[:120],None,None
        a=array.array("h",pcm[:len(pcm)//2*2]); loud=[x for x in a if abs(x)>300]; db=20*math.log10(math.sqrt(sum(x*x for x in loud)/max(1,len(loud)))/32768) if loud else -99
        if save and pcm:
            with wave.open(f"{OUT}/{k}.wav","wb") as w: w.setnchannels(1);w.setsampwidth(2);w.setframerate(24000);w.writeframes(pcm)
        return k,(f-s) if f else None,end,len(pcm)/48000,db
async def main():
    async with httpx.AsyncClient(timeout=30,headers={"xi-api-key":EK}) as h:
        async def acct(): s=(await h.get("https://api.elevenlabs.io/v1/user/subscription")).json(); v=(await h.get("https://api.elevenlabs.io/v2/voices",params={"page_size":1})).json(); return s["voice_slots_used"],s["character_count"],v.get("total_count")
        print("FORE slots/krediter/listan",await acct())
        r=await asyncio.gather(*[say(k,p) for k,p in V.items()])
        for k,t,e,d,db in r: print(f"{k:11s} {'FEL' if t is None else round(t):>6} ms slut={e} {'' if d is None else f'{d:.1f} s {db:.0f} dB'}",flush=True)
        bad=[k for k,t,*_ in r if t is None]
        if bad: print("OMFORSOK",await asyncio.gather(*[say(k,V[k]) for k in bad]))
        some=list(V.items())[::5]; q=await asyncio.gather(*[say(k,p,save=False) for k,p in some]); print("VARM igen",[(k,round(t) if t else e) for k,t,e,*_ in q])
        fl=await asyncio.gather(*[say(k,p,flush=True,save=False) for k,p in some[:3]]); print("FLUSH slutmeddelande",[(k,round(t) if t else None,e) for k,t,e,*_ in fl])
        await asyncio.sleep(4); print("EFTER",await acct())
asyncio.run(main())
