# /// script
# requires-python = ">=3.11"
# ///
"""Casts every authored person of the city to an ElevenLabs voice: writes assets/world/voices.json.

Run from the repo root: uv run --no-project features/implemented/elevenlabs_roster/cast_voices.py
Deterministic. Edit MAIN to recast somebody by hand; the rest follows sex, age and manner,
and family, housemates, workmates and people who know each other by name get different voices
(one pair of small children is left over).
"""
import collections, glob, json, os, re, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
# key: (voice id, name, sex, ages, accent, permanent, traits)
# ages: c child (<15), y young (15-29), m middle (30-54), o old (55+)
POOL = {
    # permanent, British and Australian
    "alicia": ("BFd5oBc2DDna33pSi4Gf", "Alicia", "f", "ym", "british", 1, "sharp refined"),
    "poppy": ("84fzuBWFLVJkKssGvKAV", "Poppy", "f", "ym", "british", 1, "bright rough"),
    "tess": ("4BAlflaQyhIcCfHiEI7x", "Tess", "f", "mo", "british", 1, "calm dry"),
    "imogen": ("n46kU3XMYuaHFPpA3vqt", "Imogen", "f", "ym", "british", 1, "sharp bright"),
    "florence": ("22N9cF8z0o7y23njdyaY", "Florence", "f", "mo", "british", 1, "calm warm"),
    "helen": ("ImnfuV8oxhB7ya99oJfc", "Helen", "f", "mo", "british", 1, "calm refined"),
    "evelyn": ("KKqCgJEpQqvlGXepFfmn", "Evelyn", "f", "mo", "british", 1, "refined calm"),
    "sasha": ("AyCt0WmAXUcPJR11zeeP", "Sasha", "f", "cy", "british", 1, "bright warm"),
    "chloe": ("lhgliD0TncfFOY1Nc93M", "Chloe", "f", "y", "british", 1, "bright"),
    "barb": ("aUh2Y1PwveGIMtMehG38", "Barb", "f", "ym", "british", 1, "calm refined"),
    "brenna": ("L4bD71zGAYHMT7a6MLwc", "Brenna", "f", "m", "australian", 1, "calm warm"),
    "archie": ("uGA0BTw0auurBhSTFN7g", "Archie", "m", "ym", "british", 1, "bright"),
    "sterling": ("jhBzyKbsdeM6F66SZCaK", "Sterling", "m", "mo", "british", 1, "rough calm"),
    "arthur": ("MdeqL1TMyZWz86QOELK8", "Arthur", "m", "mo", "british", 1, "refined calm"),
    "eldrin": ("6WwXjDDEMyNmFG95zycZ", "Eldrin", "m", "m", "british", 1, "sharp dry"),
    "sebastian": ("1SaGpH4wLZDmppsPYVpx", "Sebastian", "m", "mo", "british", 1, "refined sharp"),
    "goliath": ("tJhWDBTSAveEOucKUtO0", "Goliath", "m", "ym", "british", 1, "warm calm"),
    "finley": ("fnYMz3F5gMEDGMWcH1ex", "Finley", "m", "o", "british", 1, "sharp calm"),
    "kieran": ("Qgg2Tb3UNSkQVZcrV4H0", "Kieran", "m", "cy", "british", 1, "bright"),
    "callum": ("wNrcUqZN35sbTl2vAQU2", "Callum", "m", "ym", "british", 1, "warm"),
    "peter": ("bTrXJpbeuC5KgriLhQeC", "Peter", "m", "cy", "british", 1, "bright sharp"),
    "geoffrey": ("kF8twSM38uBXVCgMToG0", "Geoffrey", "m", "y", "british", 1, "refined"),
    "baxter": ("jSuBIjxMKhqIfb0wCK1F", "Baxter", "m", "ym", "australian", 1, "dry calm"),
    # permanent, American: they widen the city, and are dealt out less often
    "nora": ("iKojuowynDxcQKMFfdNK", "Nora", "f", "y", "american", 1, "warm"),
    "elise": ("Ng8oJ3Hj1kURqJwllJll", "Elise", "f", "y", "american", 1, "calm warm"),
    "maisie": ("QtY3JBOUKEB5xzrRfOKc", "Maisie", "f", "y", "american", 1, "bright warm"),
    "jade": ("FCYF8vBfwu11whOhvb94", "Jade", "f", "ym", "american", 1, "dry rough"),
    "vivian": ("dkISfGzKxPY4LQm2jnMv", "Vivian", "f", "mo", "american", 1, "warm refined"),
    "juniper": ("aMSt68OGf4xUZAnLpTU8", "Juniper", "f", "m", "american", 1, "dry calm"),
    "talia": ("OZ0L6eISlOejga3XjDFt", "Talia", "f", "m", "american", 1, "warm calm"),
    "cassidy": ("56AoDkrOh6qfVPDXZ7Pt", "Cassidy", "f", "m", "american", 1, "sharp"),
    "janet": ("eLDc7xhWxG2FElT3kUTj", "Janet", "f", "mo", "american", 1, "calm"),
    "toby": ("Z750C5Od5qXCE2K3aYgR", "Toby", "m", "cy", "american", 1, "bright warm"),
    "caleb": ("AaOhDHYJ1XLZk74lXhdE", "Caleb", "m", "y", "american", 1, "warm calm"),
    "alaric": ("gUU37agQvEpxeWrZUIMk", "Alaric", "m", "ym", "american", 1, "sharp"),
    "craig": ("J6QyEgpWnUhfFeU38ghG", "Craig", "m", "ym", "american", 1, "rough warm"),
    "julian": ("5PEXwsADjqmz7GO58o3B", "Julian", "m", "ym", "american", 1, "rough"),
    "vane": ("cymHWdiF8WjUCg6vvFxx", "Vane", "m", "mo", "american", 1, "rough dry"),
    "darian": ("gOupLcAkjEnguROwi4oS", "Darian", "m", "m", "american", 1, "warm calm"),
    "sawyer": ("8dEUmyPMdDdK91vboYih", "Sawyer", "m", "mo", "american", 1, "rough calm"),
    "kaelen": ("10NkTYmU7tSz3Kkl3Lex", "Kaelen", "m", "m", "american", 1, "rough"),
    "tim": ("6psAnGNeDguzLyTxKYvI", "Tim", "m", "m", "american", 1, "bright warm"),
    "elias": ("gcdNeREzHPJpCf9wnB0l", "Elias", "m", "mo", "american", 1, "calm warm"),
    "dylan": ("kWjdIkuzqBCnHbyAOYlF", "Dylan", "m", "m", "american", 1, "bright sharp"),
    "wyatt": ("FrS6cKLB1wg4WYgPa9GW", "Wyatt", "m", "o", "american", 1, "calm dry"),
    # two years' notice: the old and the children, whom the permanent voices lack
    "jane": ("RILOU7YmBhvwJGDGjNmP", "Jane", "f", "o", "british", 0, "dry calm"),
    "beatrice": ("kkPJzQOWz2Oz9cUaEaQd", "Beatrice", "f", "o", "british", 0, "warm calm"),
    "harriet": ("aAsWcN5jdLdiYG7Hq0YL", "Harriet", "f", "o", "british", 0, "sharp refined"),
    "michelle_c": ("kjru4e3T9JvEN2MRfe3n", "Michelle C", "f", "o", "british", 0, "warm"),
    "canny": ("lYz97gZSO1IVncLkczs4", "Canny", "f", "mo", "geordie", 0, "bright rough warm"),
    "emmaline": ("nDJIICjR9zfJExIFeSCN", "Emmaline", "f", "c", "british", 0, "bright sharp"),
    "elowen": ("3bMMFnv44fDwVPsFtKwZ", "Elowen", "f", "c", "british", 0, "bright dry"),
    "alfwyn": ("o7bn7T3k6h58H9hn9j3y", "Alfwyn", "m", "c", "british", 0, "bright"),
    "leo": ("e9aG5hBFsYhmXeNr5KaG", "Leo", "m", "cy", "british", 0, "bright warm"),
    "blondie": ("XXphLKNRxvJ1Qa95KBhX", "Blondie", "f", "c", "british", 0, "warm"),
    "georgia": ("h5EerLZbdVHFXe9rEGjM", "Georgia K", "f", "c", "british", 0, "bright warm"),
    "adam": ("U5UjeJMsOvyhYhXfZdvZ", "Adam", "m", "o", "scottish", 0, "rough dry"),
    "alistair": ("8JCUMl9Ev0c6NwL19LvI", "Alistair", "m", "o", "british", 0, "warm calm"),
    "alder": ("nTMUXLFSfbWmdKKy7nDC", "Alder", "m", "o", "irish", 0, "warm rough"),
    "daniel": ("htZQqY7WtacRNV7s62Iy", "Daniel", "m", "o", "british", 0, "rough dry"),
    "rowan": ("N8jsIhEtPnj3PWFmH8hZ", "Elder Rowan", "m", "o", "british", 0, "warm"),
    "pirate": ("4Vl3K2x290GidNvuaLm7", "Matthew Schmitz", "m", "o", "west country", 0, "rough bright"),
    "northberry": ("sAxd8ffzrizgUQNI8nre", "David Northberry", "m", "o", "lancashire", 0, "warm dry"),
}
# dB that bring each voice to the same loudness, measured on one line per voice 2026-12-30.
GAIN = {"alicia":0,"poppy":-2,"tess":4,"imogen":4,"florence":-1,"helen":1,"evelyn":1,"sasha":6,"chloe":5,"barb":1,"brenna":-1,"archie":-2,"sterling":3,"arthur":3,"eldrin":-1,"sebastian":4,"goliath":0,"finley":-1,"kieran":0,"callum":0,"peter":2,"geoffrey":1,"baxter":2,"nora":0,"elise":0,"maisie":0,"jade":3,"vivian":3,"juniper":1,"talia":0,"cassidy":0,"janet":2,"toby":2,"caleb":1,"alaric":3,"craig":0,"julian":0,"vane":0,"darian":0,"sawyer":1,"kaelen":3,"tim":0,"elias":4,"dylan":1,"wyatt":3,"jane":-1,"beatrice":-1,"harriet":3,"michelle_c":-4,"canny":0,"emmaline":-3,"elowen":-4,"alfwyn":-2,"leo":-4,"blondie":-3,"georgia":1,"adam":-2,"alistair":-4,"alder":8,"daniel":0,"rowan":-4,"pirate":-1,"northberry":2}
# Chosen by hand from who they are.
MAIN = {
    "gr8tp": "poppy", "he3nd": "emmaline", "hewsk": "sterling", "aq7ld": "beatrice", "gw4ld": "tess",
    "ak3vd": "evelyn", "dv8ll": "harriet", "em3rl": "florence", "az2sm": "barb", "bm3ot": "elowen",
    "cj9sp": "imogen", "cg6ud": "michelle_c", "e9nan": "canny", "dtib0": "jane", "fl5cp": "helen",
    "k0fb1": "brenna", "e6ptr": "alicia", "ft3tb": "sasha", "p00a3": "finley", "a9prs": "arthur",
    "amt4p": "goliath", "e3cob": "alfwyn", "et7rd": "peter", "ar5tl": "eldrin", "cb947": "callum",
    "ax5nf": "adam", "cf2rr": "sebastian", "b4hst": "vane", "hj6br": "archie", "fg2sh": "baxter",
    "fc9rn": "geoffrey", "sv3n1": "kieran",
}
MANNER = [
    (r"use few words|say little|long silences|short, dry|seldom", "dry calm"), (r"speak slowly|hard to hurry|unhurried", "calm"),
    (r"chatter|talk too much|loud|laugh", "bright"), (r"talk warmly|kind|gentle|courteous", "warm"),
    (r"blunt|clipped|sharp|direct", "sharp dry"), (r"dry jokes|dry", "dry"), (r"bargain cheerfully|cheerful|earnest", "bright warm"),
    (r"tell small stories", "warm"), (r"gruff|rough|angry", "rough"), (r"exact|meticulous|proud", "refined sharp"),
]

def band(age): return "c" if age < 15 else "y" if age < 30 else "m" if age < 55 else "o"
def tie(a, b): return zlib.crc32(f"{a}/{b}".encode())

people = {}
for path in sorted(glob.glob("lore/characters/**/*.json", recursive=True)):
    d = json.load(open(path, encoding="utf-8")); people[d["id"]] = d
homes = json.load(open("assets/world/homes.json", encoding="utf-8"))["homes"]

near = collections.defaultdict(set)
def join(ids):
    ids = [i for i in ids if i in people]
    for a in ids: near[a].update(b for b in ids if b != a)
groups = collections.defaultdict(list)
for i, d in people.items():
    for other in d["knows"] + d["children"] + [d["father"], d["mother"]]:
        if other: join([i, other])
    groups["home", (homes.get(i) or {}).get("building", i)].append(i)
    groups["work", d["district"], d["occupation_id"]].append(i)
for ids in groups.values(): join(ids)

load = collections.Counter(); cast = {}
def fits(d): return [k for k, v in POOL.items() if v[2] == d["gender"] and band(d["age"]) in v[3]]
def rank(i, d, keys):
    text = d["core_character_description"].lower()
    want = " ".join(t for p, t in MANNER if re.search(p, text)).split()
    def cost(k):
        v = POOL[k]; share = 1.0 if v[4] != "american" else 0.5
        return (sum(cast.get(n) == k for n in near[i]) * 100 + load[k] / share - 1.5 * len(set(want) & set(v[6].split())), tie(i, k))
    return sorted(keys, key=cost)
for i, k in MAIN.items(): cast[i] = k; load[k] += 2
order = {"major": 0, "minor": 1, "ambient": 2}
for i, d in sorted(people.items(), key=lambda kv: (order[kv[1]["significance"]], -len(near[kv[0]]), kv[0])):
    if i not in cast: cast[i] = rank(i, d, fits(d))[0]; load[cast[i]] += 1
reserve = {}
for i, d in people.items():
    keys = [k for k in fits(d) if k != cast[i]]
    taken = {cast[n] for n in near[i]}
    reserve[i] = sorted(keys, key=lambda k: (not POOL[k][5], k in taken, load[k], tie(i, k)))[0]

clash = sum(cast[a] == cast[b] for a in near for b in near[a]) // 2
out = {
    "schema_version": 1, "provider": "elevenlabs", "model": "eleven_v4_turbo",
    "pool": {k: {"voice_id": v[0], "name": v[1], "sex": v[2], "ages": v[3], "accent": v[4], "permanent": bool(v[5]), "gain_db": GAIN.get(k, 0)} for k, v in POOL.items()},
    "cast": {i: {"name": people[i]["name"], "voice": cast[i], "reserve": reserve[i]} for i in sorted(cast)},
}
json.dump(out, open(os.path.join(HERE, "../../../assets/world/voices.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
perm = sum(POOL[k][5] for k in cast.values())
print(f"{len(cast)} people, {len(POOL)} voices ({sum(v[5] for v in POOL.values())} permanent); {perm} people have a permanent voice; {clash} pairs who are near each other share one")
print("not permanent among main:", [people[i]["name"] for i in cast if people[i]["significance"] == "major" and not POOL[cast[i]][5]])
use = collections.Counter(cast.values()); print("most used", use.most_common(5), "least", use.most_common()[-5:], "unused", [k for k in POOL if k not in use])
print("missing in MAIN", [d["name"] for i, d in people.items() if d["significance"] == "major" and i not in MAIN], "unknown", [i for i in MAIN if i not in people])
print("wrong sex in MAIN", [people[i]["name"] for i, k in MAIN.items() if i in people and people[i]["gender"] != POOL[k][2]])
