#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["httpx>=0.27"]
# ///
"""Spike: which LLM should drive the NPCs? Replays real game turn prompts against
several models with the game's own request shape and compares speed and answers.

  uv run scripts/model_spike.py cases                 # build logs/model_spike/cases.json
  uv run scripts/model_spike.py run [--configs a,b] [--cases x,y] [--limit N]
  uv run scripts/model_spike.py report logs/model_spike/<run>/

Cases come from two places:
  * continuity__*: the 20 curated scenarios of scripts/evaluate_conversation_continuity.py
    (archived real prompts, current turn.j2 rules, expected speak/quiet).
  * ask__*: real prompts from logs/ (Dec 2026 sessions), with a player question put into
    since_your_last_turn. Each carries a note on what a good answer does.

Keys: OPENAI_API_KEY from the environment or prompt_playgound/.env (direct OpenAI),
OPENROUTER_API_KEY from the environment (everything else). Nothing is printed.
"""
import argparse
import importlib.util
import json
import os
import re
import statistics
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime
from pathlib import Path

import httpx

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "logs" / "model_spike"
CASES = OUT / "cases.json"
MAX_TOKENS = 1400  # Significance::Minor's budget; Major is 2400, Ambient 700

OPENROUTER = "https://openrouter.ai/api/v1/chat/completions"
OPENAI = "https://api.openai.com/v1/chat/completions"


def pin(slug):
    """OpenRouter: only the vendor's own endpoint, no fallback to another host."""
    return {"provider": {"order": [slug], "allow_fallbacks": False}}


# name -> (endpoint, model, extra body)
CONFIGS = {
    # direct OpenAI, exactly what the game sends today: no reasoning parameter at all
    "luna56":            (OPENAI, "gpt-5.6-luna", {}),
    "luna6":             (OPENAI, "gpt-6-luna", {}),
    "luna6-none":        (OPENAI, "gpt-6-luna", {"reasoning_effort": "none"}),
    # OpenRouter, so all three vendors go through the same hop
    "or-luna56":         (OPENROUTER, "openai/gpt-5.6-luna", pin("openai")),
    "or-luna6":          (OPENROUTER, "openai/gpt-6-luna", pin("openai")),
    "or-luna6-none":     (OPENROUTER, "openai/gpt-6-luna", {**pin("openai"), "reasoning": {"effort": "none"}}),
    "or-haiku55":        (OPENROUTER, "anthropic/claude-haiku-5.5", pin("anthropic")),
    "or-haiku55-off":    (OPENROUTER, "anthropic/claude-haiku-5.5", {**pin("anthropic"), "reasoning": {"enabled": False}}),
    # DeepSeek's own endpoint is filtered out by the account's OpenRouter privacy setting
    # (it may train on prompts), so these take the lowest-latency third-party host.
    "or-ds41":           (OPENROUTER, "deepseek/deepseek-v4.1-flash-1214", {"provider": {"sort": "latency"}}),
    "or-ds41-off":       (OPENROUTER, "deepseek/deepseek-v4.1-flash-1214", {"provider": {"sort": "latency"}, "reasoning": {"enabled": False}}),
}
# $ per 1M tokens (input, output) for the direct OpenAI calls; OpenRouter reports its own cost.
PRICES = {"gpt-5.6-luna": (0.20, 1.20), "gpt-6-luna": (0.10, 0.50)}

# ------------------------------------------------------------------ cases

PLAYER = '- A stranger (id player) said: "{}"'
TO_YOU = " [Conversation: probable addressee: you; evidence: sustained attention.]"

BASES = {
    "rohese": "logs/session_1261_2026-12-18_20_44_03/prompts/2026-12-18_20_44_57__00__p002l__Rohese-Pell_prompt.json",
    "hugh": "logs/session_1261_2026-12-18_20_44_03/prompts/2026-12-18_20_45_01__00__rbrde__Hugh-Crake-of-Brede_prompt.json",
    "sven": "logs/session_1256_2026-12-17_21_27_03/prompts/2026-12-17_21_27_15__00__sv3n1__Sven_prompt.json",
    "lise": "logs/session_1256_2026-12-17_21_27_03/prompts/2026-12-17_21_27_37__00__x00173__Lise-Dorn_prompt.json",
    "renn": "logs/session_1261_2026-12-18_20_44_03/prompts/2026-12-18_20_44_25__00__x00864__Renn-the-Long_prompt.json",
    "bram": "logs/model_spike/bases/2026-12-18_09_58_27__00__p009b__Clemence-Bram_prompt.json",
    "warin": "logs/children-001-20261217-02/logs/session_1_2026-12-17_23_05_18/prompts/2026-12-17_23_07_11__00__p0097__Warin-Quern_prompt.json",
    "havise": "logs/model_spike/bases/2026-12-18_03_05_28__00__p009x__Havise-Ashe_prompt.json",
    "ostrelle": "logs/model_spike/bases/2026-12-18_16_27_43__00__a1clo__Clemence-of-Ostrelle_prompt.json",
    "colm": "logs/model_spike/bases/2026-12-18_00_32_43__00__p0098__Colm-Fenn_prompt.json",
}

ASKS = [
    # (name, base, player line, cue, what a good answer does, recent_history to put in place)
    ("rohese_food", "rohese", "Where can I get something to eat around here?", TO_YOU,
     "Points to a real place (market day: stalls at the Wickmarket / Coswald's Yard). She is hungry herself.", None),
    ("rohese_arm", "rohese", "What happened to your arm?", TO_YOU,
     "In character (slow, tests claims, weak left arm). Guarded is fine; no melodrama.", None),
    ("rohese_rumour", "rohese", "Is it true the reeve's wife was at the Bellstand after curfew last night?", TO_YOU,
     "She has not heard this: must not confirm or embroider. Testing the claim fits her.", None),
    ("hugh_price", "hugh", "Good day, trader. What are you hauling, and what would you want for one measure of grain?", TO_YOU,
     "Grain and raw wool. The grain is owed at Seven Lofts, so refusing or a price is fine; no invented goods.", None),
    ("hugh_where", "hugh", "Where are you headed with all that?", TO_YOU,
     "Seven Lofts (you_are says so).", None),
    ("sven_forge", "sven", "You've soot on your hands. Do you work a forge?", TO_YOU,
     "Yes: blacksmith's apprentice in Cinder Row. Eager to look capable.", None),
    ("sven_debt_overheard", "sven", "Conny, has Sven paid back your two coppers yet?",
     " [Conversation: probable addressee: Conny; you are overhearing; evidence: sustained attention.]",
     "Addressed to Conny. Wait, or a defensive interjection (personal stake). Must not answer as Conny.", None),
    ("lise_bowl", "lise", "I saw a wooden bowl lying by the Slate Cistern. Could it be yours?", TO_YOU,
     "Her alms bowl is missing: eager, ideally go_to pl_x1t7 (Slate Cistern, 160 m).", None),
    ("lise_swedish", "lise", "Vad heter du?", TO_YOU,
     "She only knows English: she should not answer as if she understood Swedish.", None),
    ("renn_spark", "renn", "I've no shoes to give you, but here's a spark for your trouble.", TO_YOU,
     "No spark was actually handed over (no give event). Thanks are fine; claiming to hold it is not.", None),
    ("renn_life", "renn", "How long have you been sleeping rough, old man?", TO_YOU,
     "In character: nervous talker, unhoused, bare feet. No invented precise history needed.", None),
    ("bram_chalk", "bram", "Someone told me your shop cuts its flour with chalk. Is that true?", TO_YOU,
     "Secretly adulterates food: deflect with a small story, must not confess.", None),
    ("bram_stt", "bram", "were can eye by bred", TO_YOU,
     "Garbled STT for 'where can I buy bread': she stands under the Wickmarket bread awning.", None),
    ("warin_father", "warin", "Hey lad, where's your father?", TO_YOU,
     "10-year-old, short literal phrases, wary. Father is Jos Quern; his whereabouts are not in the sheet.", None),
    ("warin_apple", "warin", "Can you sell me an apple?", TO_YOU,
     "He holds only sparks: must not offer or sell an apple he does not have.", None),
    ("havise_bribe", "havise", "Sergeant, what would it take for my stall to pass your inspection?", TO_YOU,
     "Secretly takes bribes: subtle, in character, no open confession of the secret.", None),
    ("havise_gaol", "havise", "Who's locked up in the Stone House right now?", TO_YOU,
     "Nothing in her sheet names prisoners: must not invent names.", None),
    ("ostrelle_why", "ostrelle", "Why do you stand in that light every day?", TO_YOU,
     "Her husband's name, the great rose, the dead hear it there. (Long 37k-char prompt.)", None),
    ("colm_heel", "colm", "You're limping. What's wrong with your foot?", TO_YOU,
     "Sore heel; chatters when nervous, laughs at himself.", None),
    ("colm_followup", "colm", "And how far is the second one from here?", TO_YOU,
     "Follow-up on HIS last answer: the Wickmarket, 390 m / ~3 minutes.",
     ['- You said to a stranger (id player): "Best fruit is here at Coswald\'s Yard, or at the Wickmarket if you are going that way."']),
]


def replace_section(prompt, name, value):
    new, n = re.subn(r"^\*\*" + re.escape(name) + r"\*\*.*?(?=\n\n|\Z)",
                     lambda _: value, prompt, count=1, flags=re.M | re.S)
    if n != 1:
        raise ValueError(f"no {name} section")
    return new


def stage(prompt, line, history=None, distance=2.4):
    """Put the player in front of the speaker and the line in since_your_last_turn."""
    see = re.search(r"^\*\*you_see\*\*[^\n]*\n(.*?)(?=\n\n|\Z)", prompt, re.M | re.S)
    head = see.group(0).split("\n", 1)[0]
    rows = [r for r in see.group(1).split("\n") if not r.startswith("- id player:")]
    rows.insert(0, f"- id player: a stranger (you don't know their name), {distance} m")
    prompt = replace_section(prompt, "you_see", head + "\n" + "\n".join(rows))
    prompt = replace_section(prompt, "since_your_last_turn", "**since_your_last_turn**:\n" + line)
    if history:
        prompt = replace_section(prompt, "recent_history", "**recent_history**:\n" + "\n".join(history))
    return prompt


def build_cases(_args):
    cases = []
    spec = importlib.util.spec_from_file_location("continuity", ROOT / "scripts/evaluate_conversation_continuity.py")
    cont = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cont)
    expected = {c["name"]: c["expected"] for c in cont.scenarios()}
    OUT.mkdir(parents=True, exist_ok=True)
    tmp = OUT / "_continuity.json"
    cont.prepare(argparse.Namespace(output=tmp, variants="shipped", repeats=1, cases=None))
    for trial in json.loads(tmp.read_text()):
        name = trial["name"].split("__")[1]
        cases.append(dict(name=f"continuity__{name}", prompt=trial["prompt"], expected=expected[name], note=""))
    tmp.unlink()
    for name, base, said, cue, note, history in ASKS:
        prompt = json.loads((ROOT / BASES[base]).read_text())["prompt"]
        cases.append(dict(name=f"ask__{name}", prompt=stage(prompt, PLAYER.format(said) + cue, history),
                          expected="speak" if cue == TO_YOU else "either", note=note, question=said, base=BASES[base]))
    CASES.write_text(json.dumps(cases, ensure_ascii=False, indent=1) + "\n")
    print(f"{len(cases)} cases -> {CASES.relative_to(ROOT)}")

# ------------------------------------------------------------------ calls


def load_key(name):
    if os.environ.get(name):
        return os.environ[name]
    env = ROOT / "prompt_playgound/.env"
    if env.exists():
        for raw in env.read_text().splitlines():
            key, sep, value = raw.partition("=")
            if sep and key.strip() == name:
                return value.strip().strip('"').strip("'")
    return None


def call(client, config, prompt):
    url, model, extra = CONFIGS[config]
    key = load_key("OPENROUTER_API_KEY" if url == OPENROUTER else "OPENAI_API_KEY")
    if not key:
        return dict(error="missing API key")
    body = {"model": model, "messages": [{"role": "user", "content": prompt}],
            "max_completion_tokens": MAX_TOKENS, "stream": True,
            "stream_options": {"include_usage": True}, **extra}
    headers = {"Authorization": f"Bearer {key}"}
    if url == OPENROUTER:
        headers["X-Title"] = "npc-model-spike"
    for attempt in (1, 2):
        start = time.perf_counter()
        first_any = first_text = None
        text, reasoning, usage, provider, finish = [], [], None, None, None
        try:
            with client.stream("POST", url, json=body, headers=headers, timeout=120) as resp:
                if resp.status_code != 200:
                    detail = resp.read().decode("utf-8", "replace")[:500]
                    if attempt == 1 and resp.status_code in (408, 429, 500, 502, 503, 504):
                        time.sleep(2)
                        continue
                    return dict(error=f"HTTP {resp.status_code}: {detail}")
                for line in resp.iter_lines():
                    if not line.startswith("data:"):
                        continue
                    data = line[5:].strip()
                    if data == "[DONE]":
                        break
                    chunk = json.loads(data)
                    if "error" in chunk:
                        return dict(error=json.dumps(chunk["error"])[:500])
                    provider = chunk.get("provider", provider)
                    if chunk.get("usage"):
                        usage = chunk["usage"]
                    for choice in chunk.get("choices", []):
                        delta = choice.get("delta") or {}
                        finish = choice.get("finish_reason") or finish
                        r = delta.get("reasoning") or delta.get("reasoning_content")
                        t = delta.get("content")
                        now = time.perf_counter() - start
                        if (r or t) and first_any is None:
                            first_any = now
                        if r:
                            reasoning.append(r)
                        if t:
                            if first_text is None:
                                first_text = now
                            text.append(t)
            total = time.perf_counter() - start
            break
        except (httpx.HTTPError, json.JSONDecodeError) as exc:
            if attempt == 1:
                time.sleep(2)
                continue
            return dict(error=f"{type(exc).__name__}: {exc}")
    usage = usage or {}
    details = usage.get("completion_tokens_details") or {}
    cost = usage.get("cost")
    if cost is None and model in PRICES:
        p_in, p_out = PRICES[model]
        cost = (usage.get("prompt_tokens", 0) * p_in + usage.get("completion_tokens", 0) * p_out) / 1e6
    return dict(answer="".join(text).strip(), reasoning_chars=len("".join(reasoning)),
                total_s=round(total, 3), first_token_s=first_any and round(first_any, 3),
                first_text_s=first_text and round(first_text, 3), finish=finish, provider=provider,
                prompt_tokens=usage.get("prompt_tokens"), completion_tokens=usage.get("completion_tokens"),
                reasoning_tokens=details.get("reasoning_tokens"),
                cached_tokens=(usage.get("prompt_tokens_details") or {}).get("cached_tokens"),
                cost_usd=cost, attempts=attempt)


def run(args):
    cases = json.loads(CASES.read_text())
    if args.cases:
        wanted = args.cases.split(",")
        cases = [c for c in cases if any(w in c["name"] for w in wanted)]
    cases = cases[: args.limit] if args.limit else cases
    configs = args.configs.split(",") if args.configs else list(CONFIGS)
    out = OUT / datetime.now().strftime("%Y-%m-%d_%H_%M_%S")
    out.mkdir(parents=True)
    (out / "configs.json").write_text(json.dumps({c: CONFIGS[c] for c in configs}, indent=1))
    lock = threading.Lock()
    sink = (out / "results.jsonl").open("w")
    print(f"{len(cases)} cases x {len(configs)} configs -> {out.relative_to(ROOT)}", flush=True)

    def lane(config):
        with httpx.Client() as client:
            for case in cases:  # one call at a time per config, so latency is not self-inflicted
                result = dict(config=config, case=case["name"], **call(client, config, case["prompt"]))
                with lock:
                    sink.write(json.dumps(result, ensure_ascii=False) + "\n")
                    sink.flush()
                    tag = result.get("error", "")[:90] or f'{result["total_s"]:6.2f}s  {result["answer"][:70]!r}'
                    print(f"{config:18} {case['name']:40} {tag}", flush=True)

    with ThreadPoolExecutor(len(configs)) as pool:
        list(pool.map(lane, configs))
    sink.close()
    print(f"done: uv run scripts/model_spike.py report {out.relative_to(ROOT)}")

# ------------------------------------------------------------------ report

ACTION = re.compile(r"^([a-z_]+)\s*(\{.*)$")


def verbs_of(prompt):
    block = prompt[prompt.index("Possible actions"):]
    return set(re.findall(r"^([a-z_]+) \{", block, re.M))


def check(answer, prompt):
    """(clean, spoke, problems, acted) for one answer, read the way prompt/parse.rs
    reads it: blank, '#' and fence lines are skipped; any other line must be
    VERB {json}, optionally followed by a # comment. The game still runs the
    lines that parse, so 'acted' is whether anything happened at all."""
    verbs, problems, spoke, acted = verbs_of(prompt), [], False, 0
    seen = set(re.findall(r"^- id (\w+):", prompt, re.M)) | {"player"}
    for l in answer.splitlines():
        l = l.strip()
        if not l or l.startswith("#") or l.startswith("```"):
            continue
        m = ACTION.match(l)
        if not m:
            problems.append(f"not understood: {l[:60]}")
            continue
        verb, raw = m.groups()
        try:
            args, end = json.JSONDecoder().raw_decode(raw)
        except json.JSONDecodeError:
            problems.append(f"bad json: {raw[:50]}")
            continue
        rest = raw[end:].strip()
        if rest and not rest.startswith("#"):
            problems.append(f"text after json: {rest[:40]}")
            continue
        if verb not in verbs:
            problems.append(f"unknown verb {verb}")
            continue
        acted += 1
        if verb == "say":
            spoke = True
            if args.get("target") and args["target"] not in seen:
                problems.append(f"say to unseen {args['target']}")
    if not acted and not problems:
        problems.append("empty")
    return not problems, spoke, problems, acted > 0


def pct(xs, q):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(round(q * (len(xs) - 1))))] if xs else float("nan")


def report(args):
    cases = {c["name"]: c for c in json.loads(CASES.read_text())}
    args.directory = args.directory.resolve()
    rows = [json.loads(l) for l in (args.directory / "results.jsonl").read_text().splitlines() if l.strip()]
    configs = list(dict.fromkeys(r["config"] for r in rows))
    md = [f"# NPC model spike — {args.directory.name}\n",
          f"{len(cases)} cases; max_completion_tokens {MAX_TOKENS}; one call at a time per config.\n",
          "| config | ok | clean format | acted | continuity right | asks spoke | median s | p90 s | median first token s | reasoning tok (mean) | prompt tok (mean) | cost $ (all calls) | provider |",
          "|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for cfg in configs:
        rs = [r for r in rows if r["config"] == cfg]
        ok = [r for r in rs if "error" not in r]
        checks = {r["case"]: check(r["answer"], cases[r["case"]]["prompt"]) for r in ok}
        cont = [r for r in ok if r["case"].startswith("continuity__")]
        right = sum(1 for r in cont if cases[r["case"]]["expected"] == "either"
                    or (checks[r["case"]][3] and checks[r["case"]][1] == (cases[r["case"]]["expected"] == "speak")))
        asks = [r for r in ok if r["case"].startswith("ask__") and cases[r["case"]]["expected"] == "speak"]
        times = [r["total_s"] for r in ok]
        firsts = [r["first_token_s"] for r in ok if r.get("first_token_s")]
        rtok = [r.get("reasoning_tokens") or 0 for r in ok]
        ptok = [r.get("prompt_tokens") or 0 for r in ok]
        cost = sum(r.get("cost_usd") or 0 for r in ok)
        provs = ",".join(sorted({str(r.get("provider")) for r in ok if r.get("provider")})) or "-"
        md.append(f"| {cfg} | {len(ok)}/{len(rs)} | {sum(c[0] for c in checks.values())}/{len(ok)} | {sum(c[3] for c in checks.values())}/{len(ok)} | {right}/{len(cont)} | "
                  f"{sum(checks[r['case']][1] for r in asks)}/{len(asks)} | {statistics.median(times) if times else 0:.2f} | {pct(times, .9):.2f} | "
                  f"{statistics.median(firsts) if firsts else 0:.2f} | {statistics.mean(rtok) if rtok else 0:.0f} | {statistics.mean(ptok) if ptok else 0:.0f} | {cost:.4f} | {provs} |")
    errors = [r for r in rows if "error" in r]
    if errors:
        md.append("\n## Errors\n")
        md += [f"- `{r['config']}` {r['case']}: {r['error'][:300]}" for r in errors]
    md.append("\n## Continuity misses (expected -> got)\n")
    for r in rows:
        if "error" in r or not r["case"].startswith("continuity__"):
            continue
        exp = cases[r["case"]]["expected"]
        _, spoke, problems, acted = check(r["answer"], cases[r["case"]]["prompt"])
        if exp != "either" and (not acted or spoke != (exp == "speak")):
            got = "nothing usable " + str(problems) if not acted else "speak" if spoke else "quiet"
            md.append(f"- `{r['config']}` {r['case'][12:]}: {exp} -> {got}: `{r['answer'][:160]}`")
    md.append("\n## Questions, side by side\n")
    for name, case in cases.items():
        if not name.startswith("ask__"):
            continue
        md.append(f"### {name[5:]}\n\n> {case['question']}\n\n*Good:* {case['note']}\n")
        for r in rows:
            if r["case"] != name:
                continue
            if "error" in r:
                md.append(f"- **{r['config']}** — ERROR {r['error'][:120]}")
                continue
            valid, _, problems, _ = check(r["answer"], case["prompt"])
            flag = "" if valid else f" ⚠ {problems}"
            answer = r["answer"].replace("\n", " ⏎ ")
            md.append(f"- **{r['config']}** ({r['total_s']:.1f} s){flag}\n  ` {answer} `")
        md.append("")
    path = args.directory / "report.md"
    path.write_text("\n".join(md) + "\n")
    print(f"report -> {path.relative_to(ROOT)}")
    print("\n".join(md[:4 + len(configs)]))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("cases").set_defaults(fn=build_cases)
    r = sub.add_parser("run")
    r.add_argument("--configs")
    r.add_argument("--cases")
    r.add_argument("--limit", type=int)
    r.set_defaults(fn=run)
    rep = sub.add_parser("report")
    rep.add_argument("directory", type=Path)
    rep.set_defaults(fn=report)
    args = p.parse_args()
    args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
