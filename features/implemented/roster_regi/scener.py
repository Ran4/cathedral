"""Nine prompts in which somebody answers the player, to see when the language model takes up `how`.

  cargo build -p cathedral-backends --bin cathedral-headless
  python3 features/implemented/roster_regi/scener.py OUT

No model is asked and nothing is paid here: the offline cast only makes the prompts. Each file is one
whole prompt, for `cathedral-headless --one-shot FILE` or scripts/first_word.py. The name says what is hoped for.
"""
import pathlib, re, subprocess, sys

SCENES = [  # name, office, what the player says
    ("viska_1", "watch", "Psst. Somebody is asleep behind that door. Did you see who went in?"),
    ("viska_2", "snuffing", "Nobody must hear this. Who in this ward takes bribes?"),
    ("trott_1", "snuffing", "You look worn out. Has it been a long day?"),
    ("trott_2", "lamplight", "Still on your feet at this hour? How are you?"),
    ("ropa_1", "high_wick", "Fire! There is a fire over there! Warn everybody in the square!"),
    ("ropa_2", "high_wick", "I cannot hear you from over here! Say it louder! What is your name?"),
    ("vanlig_1", "high_wick", "Good day. Where can I buy bread?"),
    ("vanlig_2", "dayspring", "Good morning. What do you do for a living?"),
    ("vanlig_3", "lamplight", "Good evening. Which way is it to Ford Well?"),
]
out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
for name, office, text in SCENES:
    run = ["target/debug/cathedral-headless", "--fake", "-v", "-t", "3", "--voice-directions",
           "--start-office", office, "--start-day", "2", "--say", text]
    said = subprocess.run(run, capture_output=True, text=True, check=True).stderr
    prompts = re.findall(r"--- prompt for (.+?) ---\n(.*?)\n--- reply from", said, re.S)
    heard = [(who, prompt) for who, prompt in prompts if text in prompt]
    if not heard:
        raise SystemExit(f"{name}: nobody heard it, only {[who for who, _ in prompts]} had a turn")
    who, prompt = heard[0]
    (out / f"{name}.md").write_text(prompt)
    print(f"{name}: {who}, {len(prompt)} characters, {len(re.findall('^- id ', prompt, re.M))} seen")
