#!/bin/bash
# Låter projektet på Claude Cloud starta trådar på den här datorn, för bilder ur spelet och fartmätning: molnet har
# inget grafikkort. Kopplingen finns så länge skriptet går. När och av vem den startas står i orchestration_prompt.md.
set -euo pipefail

huvudmapp=/home/ran/src/rust/cathedralbevy
namn=cathedral-datorn
claude=$HOME/.local/bin/claude
installningar=$HOME/.local/state/$namn/settings.json

if [ "$(hostname)" != ran-4070 ]; then
    echo "Bara för ran-4070, det här är $(hostname)." >&2
    exit 1
fi
if pgrep -u "$USER" -f "remote-control --name $namn" >/dev/null; then
    echo "Kopplingen är redan igång."
    exit 0
fi

# Trådarna går på projektets konto, vars mapp inte har några egna gränser. De får samma sandlåda och regler som
# vanliga sessioner på datorn. Filen ligger där sandlådan inte låter dem skriva.
mkdir -p "$(dirname "$installningar")"
python3 -I - "$HOME/.claude/settings.json" "$installningar" <<'PY'
import json, sys

egna = json.load(open(sys.argv[1]))
if not egna.get("sandbox", {}).get("enabled"):
    sys.exit("Sandlådan är inte på i " + sys.argv[1] + ", startar inte.")
regler = {k: v for k, v in egna.get("permissions", {}).items() if k in ("deny", "ask", "disableBypassPermissionsMode")}
with open(sys.argv[2], "w") as ut:
    json.dump({"permissions": regler | {"defaultMode": "auto"}, "sandbox": egna["sandbox"], "autoCompactEnabled": True}, ut, indent=2)
PY

# Startas skriptet av en Claude-session får trådarna inte ärva den sessionens variabler.
for v in $(compgen -e | grep -E '^(CLAUDE|ANTHROPIC)' || true); do unset "$v"; done
export CLAUDE_CONFIG_DIR=$HOME/.claude-gmail
cd "$huvudmapp"

# Det som trådarna startar utanför byggtjänsten hålls på de åtta små kärnorna och går undan för den som sitter vid datorn.
exec nice -n 10 taskset -c 12-19 "$claude" remote-control --name "$namn" --spawn worktree --capacity 3 \
    --no-create-session-in-dir --permission-mode auto --settings "$installningar"
