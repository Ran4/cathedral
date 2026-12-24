#!/usr/bin/env bash
# Endast som innehåll i integratörens redan låsta tjänstejobb. Skickar inga jobb.
set -euo pipefail
umask 077
root=/home/ran/src/rust/cathedralbevy
[[ $PWD == "$root" && $# -ge 3 ]]
grep -Fq '/cathedral-alibi-build.service' /proc/self/cgroup
revision=$1
binary_sha=$2
series=$3
shift 3
[[ $revision =~ ^[0-9a-f]{40}$ && $binary_sha =~ ^[0-9a-f]{64}$ ]]
kit=$(cd "$(dirname "$0")" && pwd -P)
game=$(realpath -e "${CARGO_TARGET_DIR:-$root/target}/debug/cathedralbevy")
sources=(Cargo.toml Cargo.lock src crates assets lore default_config.ron)
check_inputs() {
    [[ $(git rev-parse HEAD) == "$revision" && -x $game ]]
    git --no-optional-locks diff --exit-code HEAD -- "${sources[@]}"
    printf '%s  %s\n' "$binary_sha" "$game" | sha256sum --check --quiet
}
check_inputs
case "$series" in
    day01|street01|survey01) office=dayspring ;;
    noon01|narrow01|focus01) office=highwick ;;
    dusk01) office=lamplight ;;
    night01) office=snuffing ;;
    *) exit 2 ;;
esac
# Kräv en befintlig kanonisk förälder. Endast en ny privat katalog får användas.
workroot=/home/ran/tmp/cathedralbevy
parent=${CATHEDRAL_VIEW_ROOT:-$workroot}
[[ $parent == "$workroot" || $parent == "$workroot"/* ]]
[[ -d $parent && $(realpath -e -- "$parent") == "$parent" ]]
export TMPDIR="$workroot" UV_CACHE_DIR="$workroot/uv-cache"
run=$(mktemp -d "$parent/cathedral-vyer-$series-XXXXXXXX")
[[ -O $run && $(realpath -e -- "$run") == "$run" ]]
echo "VERTICAL_RUN=$run"
mkdir "$run"/{saves,tmp,cache}
printf '%s\n' "$revision" > "$run/revision.txt"
printf '%s\n' "$binary_sha" > "$run/binary.sha256"
uv --cache-dir "$run/cache/uv" run --no-project --offline --no-python-downloads \
    --python /usr/bin/python3 python -I -B "$kit/vyer.py" plan "$series" "$@" > "$run/drive.txt"
[[ -s $run/drive.txt ]]
sed -e 's/tts_backend: "local"/tts_backend: "off"/' -e 's/fake_backend: false/fake_backend: true/' \
    -e "s/start_office: \"dayspring\"/start_office: \"$office\"/" \
    "$root/default_config.ron" > "$run/config.ron"
grep -Fq 'tts_backend: "off"' "$run/config.ron"
grep -Fq 'fake_backend: true' "$run/config.ron"
grep -Fq "start_office: \"$office\"" "$run/config.ron"
# Dölj den verkliga roten. Speldata läses via de två skrivskyddade katalogerna.
box=(bwrap --die-with-parent --unshare-net --ro-bind / / --dev-bind /dev /dev --bind "$run" "$run"
     --tmpfs "$root" --ro-bind "$root/assets" "$root/assets" --ro-bind "$root/lore" "$root/lore"
     --ro-bind "$game" "$root/cathedralbevy" --ro-bind "$run/config.ron" "$root/config.ron"
     --bind "$run/saves" "$root/saves" --remount-ro "$root" --chdir "$run")
cd "$run"
env -i HOME="$run" PATH=/usr/bin:/bin LANG=C.UTF-8 TMPDIR="$run/tmp" XDG_CACHE_HOME="$run/cache" \
    DISPLAY=:0 WINIT_UNIX_BACKEND=x11 WINIT_X11_SCALE_FACTOR=1 XDG_RUNTIME_DIR=/run/user/1000 \
    XAUTHORITY="${XAUTHORITY:-/home/ran/.Xauthority}" BEVY_ASSET_ROOT="$root" \
    ALSA_CONFIG_PATH=/dev/null PULSE_SERVER="unix:$run/no-audio" RUST_LOG='warn,cathedralbevy::city=info' \
    CATHEDRAL_CITY=level CATHEDRAL_HEADLESS=1 CATHEDRAL_FAKE_BACKEND=1 CATHEDRAL_DRIVE_RES=1920x1080 \
    CATHEDRAL_DRIVE_RESIDENT_EVIDENCE=1 CATHEDRAL_DRIVE_TIMEOUT=3000 \
    CATHEDRAL_DRIVE="$(cat drive.txt)" "${box[@]}" "$root/cathedralbevy" >game.log 2>&1 || {
        tail -18 game.log >&2
        exit 1
    }
grep -Eq '^\[drive\] [0-9.]+s online$' game.log
if grep -Eiq 'failed to (process|compile|load).*shader|shader.*(validation|compilation) error|wgpu error|panicked at|wait-online timed out' game.log; then
    echo "Granska $run/game.log" >&2
    exit 1
fi
cd "$root"
check_inputs
echo "PNG $run/logs/latest_session/screenshots"
