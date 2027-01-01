#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["httpx>=0.27"]
# ///
"""What does the player wait for: the model's first word, or the rest of its answer?

Streams real prompts with the game's own request shape and notes when every piece of the
answer came, so that a voice that starts after the first sentence can be compared with one
that waits for the whole answer. Made for features/implemented/roster_strommat_svar.md.

  uv run scripts/first_word.py cases                          # how many prompts, how long
  uv run scripts/first_word.py run --output DIR [--models a,b+none] [--repeats 2]   # COSTS MONEY
  uv run scripts/first_word.py report DIR

`run` needs OPENAI_API_KEY in the environment or prompt_playgound/.env, and stops before it
has spent --cap dollars, counted at the dearer of the prices known for the model. `+none` after
a model is `reasoning_effort: "none"`, which the game sends when somebody answers the player.
Without it the model thinks for as long as it likes before it writes. Every model and repeat is a lane of its own, which
asks one thing at a time as the game does.
The prompts are the twenty scenes of evaluate_conversation_continuity.py and ten plain
questions put to the same people.
"""
import argparse
import importlib.util
import json
import os
import re
import statistics
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
URL = "https://api.openai.com/v1/chat/completions"
MAX_TOKENS = 1400  # Significance::Minor's budget, as in model_spike.py
# Dollars per million tokens, in and out: the dearer of llm.rs and model_spike.py.
PRICES = {"gpt-5.6-luna": (1.00, 6.00), "gpt-6-luna": (0.10, 0.50)}
TO_YOU = " [Conversation: probable addressee: you; evidence: sustained attention.]"
QUESTIONS = [
    ("sibbe", "What do you trade in, and is business good this week?"),
    ("sibbe", "Where can I get something to eat around here?"),
    ("rohese", "How do you prove that an oil jar has not been watered?"),
    ("rohese", "Is it far to the Wickmarket from here?"),
    ("petronel", "What is it like to live in this part of the city?"),
    ("petronel", "Have you heard any news today?"),
    ("aldith", "What are you doing today?"),
    ("aldith", "Who should I talk to if I have been robbed?"),
    ("lark", "What sort of work do you do?"),
    ("lark", "Can you tell me how to get to the cathedral?"),
]


def continuity():
    spec = importlib.util.spec_from_file_location(
        "continuity", ROOT / "scripts/evaluate_conversation_continuity.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def cases(directory=None):
    if directory:  # a prompt per file, each put to somebody who should answer
        return [dict(name=path.stem, prompt=path.read_text(), expected="speak")
                for path in sorted(directory.iterdir()) if path.is_file()]
    module = continuity()
    found = [dict(name=f"scene__{s['name']}", prompt=module.apply_policy(s["prompt"]), expected=s["expected"])
             for s in module.scenarios()]
    sheets = {}
    for path in (module.EVIDENCE / "fixtures").glob("*.json"):
        sheets[path.stem] = json.loads(path.read_text())["prompt"]
    for number, (who, question) in enumerate(QUESTIONS):
        prompt = module.apply_policy(sheets[who])
        prompt = module.replace_section(
            prompt, "since_your_last_turn",
            f'**since_your_last_turn**:\n- A stranger (id player) said: "{question}"{TO_YOU}')
        found.append(dict(name=f"ask__{number}_{who}", prompt=prompt, expected="speak"))
    return found


def key():
    if os.environ.get("OPENAI_API_KEY"):
        return os.environ["OPENAI_API_KEY"]
    env = ROOT / "prompt_playgound/.env"
    for raw in env.read_text().splitlines() if env.exists() else []:
        name, sep, value = raw.partition("=")
        if sep and name.strip() == "OPENAI_API_KEY":
            return value.strip().strip("\"'")
    raise SystemExit("no OPENAI_API_KEY")


def ask(client, url, secret, lane, prompt):
    model, _, effort = lane.partition("+")
    body = {"model": model,
            "messages": [{"role": "user", "content": [{"type": "text", "text": prompt}]}],
            "max_completion_tokens": MAX_TOKENS,
            "stream": True, "stream_options": {"include_usage": True},
            **({"reasoning_effort": effort} if effort else {})}
    start = time.perf_counter()
    marks, usage, finish = [], {}, None
    with client.stream("POST", url, json=body, timeout=60,
                       headers={"Authorization": f"Bearer {secret}"}) as response:
        if response.status_code != 200:
            return dict(error=f"HTTP {response.status_code}: "
                              f"{response.read().decode('utf-8', 'replace')[:300]}")
        headers = time.perf_counter() - start
        for line in response.iter_lines():
            if not line.startswith("data:") or line[5:].strip() == "[DONE]":
                continue
            chunk = json.loads(line[5:])
            if "error" in chunk:
                return dict(error=json.dumps(chunk["error"])[:300])
            usage = chunk.get("usage") or usage
            for choice in chunk.get("choices", []):
                finish = choice.get("finish_reason") or finish
                text = (choice.get("delta") or {}).get("content")
                if text:
                    marks.append([round(time.perf_counter() - start, 4), text])
    return dict(total_s=round(time.perf_counter() - start, 4), headers_s=round(headers, 4),
                marks=marks, finish=finish, usage=usage)


def run(args):
    import httpx
    args.output.mkdir(parents=True)
    secret, lock, scenes = key(), threading.Lock(), cases(args.prompts)[: args.limit]
    spent = asked = 0

    def lane(model, repeat):
        nonlocal spent, asked
        price = PRICES[model.partition("+")[0]]
        with httpx.Client() as client:
            for case in scenes:
                # Four characters to a token is on the dear side for these prompts.
                worst = (len(case["prompt"]) / 4 * price[0] + MAX_TOKENS * price[1]) / 1e6
                with lock:
                    if spent + worst > args.cap:
                        print(f"{model} stops: the next answer might pass the cap", flush=True)
                        return
                    spent += worst
                try:
                    row = ask(client, args.url, secret, model, case["prompt"])
                except httpx.HTTPError as error:
                    row = dict(error=f"{type(error).__name__}: {error}")
                usage = row.get("usage") or {}
                row = dict(model=model, case=case["name"], expected=case["expected"], repeat=repeat, **row)
                with lock:
                    if usage:
                        spent += (usage["prompt_tokens"] * price[0]
                                  + usage["completion_tokens"] * price[1]) / 1e6 - worst
                    asked += 1
                    sink.write(json.dumps(row, ensure_ascii=False) + "\n")
                    if "error" in row:
                        print(model, case["name"], row["error"], flush=True)

    lanes = [(model, repeat) for model in args.models.split(",") for repeat in range(args.repeats)]
    with (args.output / "results.jsonl").open("w") as sink, ThreadPoolExecutor(len(lanes)) as pool:
        for done in [pool.submit(lane, *each) for each in lanes]:
            done.result()
    print(f"{asked} answers, at most ${spent:.4f}")


# ------------------------------------------------------------------ what came when

SAY = re.compile(r'^say\s*\{.*?"text"\s*:\s*"', re.M)
# The end of a sentence inside the JSON string: its mark, a closing quote perhaps, and a space.
SENTENCE = re.compile(r'[.!?…]+(?:\\"|[’”\'])?(?=\s)')


def moments(row):
    """Seconds to the first word, to the first whole sentence, to the whole first `say`, to the end."""
    answer, upto = "", []
    for at, text in row["marks"]:
        answer += text
        upto.append((len(answer), at))

    def when(length):
        return next(at for size, at in upto if size >= length)

    found = dict(answer=answer, first=upto[0][1] if upto else None, end=row["total_s"])
    opening = SAY.search(answer)
    if not opening:
        return found
    rest = answer[opening.end():]
    closing = re.search(r'(?<!\\)"', rest)
    text = rest[: closing.start()] if closing else rest
    line = re.search(r"\n|\Z", rest).start()
    found.update(text=text, said=when(min(opening.end() + line, len(answer))),
                 speech=when(opening.end() + 1))
    sentence = SENTENCE.search(text)
    # One character more, for the space is what tells that the sentence is over.
    found.update(sentences=len(SENTENCE.findall(text)) + 1,
                 sentence=when(min(opening.end() + sentence.end() + 1, len(answer)))
                 if sentence else found["said"])
    return found


def report(args):
    rows = [json.loads(line) for line in (args.directory / "results.jsonl").read_text().splitlines()]
    for model in dict.fromkeys(row["model"] for row in rows):
        mine = [row for row in rows if row["model"] == model]
        good = [moments(row) for row in mine if row.get("marks")]
        said = [m for m in good if "text" in m]
        # Whether those spoke who should, and those kept quiet who should.
        asked = [(row["expected"], "text" in moments(row)) for row in mine
                 if row.get("marks") and row.get("expected", "either") != "either"]
        right = sum(spoke == (expected == "speak") for expected, spoke in asked)
        print(f"\n## {model}: {len(mine)} answers, {len(mine) - len(good)} failed, {len(said)} that speak, "
              f"{right} of {len(asked)} rightly spoke or kept quiet\n")
        if not said:
            continue
        tokens = [row["usage"].get("completion_tokens", 0) for row in mine if row.get("marks")]
        hidden = [(row["usage"].get("completion_tokens_details") or {}).get("reasoning_tokens") or 0
                  for row in mine if row.get("marks")]
        columns = {
            "first word": [m["first"] for m in said],
            "first word of the line": [m["speech"] for m in said],
            "first sentence whole": [m["sentence"] for m in said],
            "the `say` whole": [m["said"] for m in said],
            "the answer whole": [m["end"] for m in said],
            "saved by the first sentence": [m["end"] - m["sentence"] for m in said],
            "saved by the whole `say`": [m["end"] - m["said"] for m in said],
        }
        print("| seconds | median | p10 | p90 | worst |\n|---|---|---|---|---|")
        for name, values in columns.items():
            values = sorted(values)
            at = lambda q: values[round(q * (len(values) - 1))]
            print(f"| {name} | {statistics.median(values):.2f} | {at(.1):.2f} | {at(.9):.2f} | {values[-1]:.2f} |")
        many = sum(m["sentences"] > 1 for m in said)
        print(f"\n{many} of {len(said)} lines have more than one sentence; the line is "
              f"{statistics.median(len(m['text']) for m in said):.0f} characters in median. "
              f"Tokens out {statistics.median(tokens):.0f} in median, {statistics.median(hidden):.0f} of them "
              f"thought and not written.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("cases").set_defaults(act=lambda _: print(
        "\n".join(f"{len(case['prompt']):6} {case['name']}" for case in cases())))
    go = sub.add_parser("run")
    go.add_argument("--output", type=Path, required=True)
    go.add_argument("--models", default="gpt-5.6-luna,gpt-6-luna")
    go.add_argument("--repeats", type=int, default=2)
    go.add_argument("--prompts", type=Path, help="a directory of prompts to send in place of its own")
    go.add_argument("--limit", type=int)
    go.add_argument("--cap", type=float, default=0.45)
    go.add_argument("--url", default=URL)
    go.set_defaults(act=run)
    tell = sub.add_parser("report")
    tell.add_argument("directory", type=Path)
    tell.set_defaults(act=report)
    args = parser.parse_args()
    args.act(args)


if __name__ == "__main__":
    main()
