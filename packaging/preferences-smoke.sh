#!/bin/bash
# Real GUI preference round trip with clean HOME, different launch CWDs, and no
# theme or language flags on the relaunch. Never modify real user settings.
set -euo pipefail
app="$(realpath "${1:-target/release/ply}")"
out="$(realpath -m "${2:-native-ui-qa}")"
mkdir -p "$out"
scratch="$(mktemp -d)"
pid=""
cleanup(){ if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || :; wait "$pid" 2>/dev/null || :; fi; rm -rf "$scratch"; }
trap cleanup EXIT
export HOME="$scratch/home" XDG_DATA_HOME="$scratch/data" XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME=""
export LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2
mkdir -p "$HOME/.config/ply" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" "$scratch/first" "$scratch/second"
printf 'vi\n' > "$HOME/.config/ply/language.txt"
pref="$HOME/.config/ply/preferences.json"
window=""
launch(){
 local cwd="$1" log="$2";shift 2
 (cd "$cwd";exec "$app" "$@") >"$out/$log.log" 2>&1 & pid=$!
 window=""
 for attempt in $(seq 1 100); do
  if ! kill -0 "$pid" 2>/dev/null; then cat "$out/$log.log";return 1;fi
  window="$(xdotool search --onlyvisible --name 'Ply$' 2>/dev/null | head -n1 || :)"
  [ -n "$window" ] && break
  sleep 0.15
 done
 test -n "$window";xdotool windowsize "$window" 1360 850;xdotool windowfocus "$window";sleep 3
}
capture(){ xdotool mousemove --window "$window" 680 85;sleep 0.5;import -window "$window" "$out/$1.png"; }
quit_clean(){
 # The application's own custom close button, not kill or a window manager.
 xdotool mousemove --window "$window" 1338 22 click 1
 for attempt in $(seq 1 40); do if ! kill -0 "$pid" 2>/dev/null; then wait "$pid";pid="";return 0;fi;sleep 0.15;done
 echo "Ply did not quit through its own close button";return 1
}
launch "$scratch/first" preferences-first
capture preferences-before
# Toggle the same toolbar controls a user uses, then a durable display option
# and the Learn dock. The neutral pointer prevents tooltip artifacts.
xdotool mousemove --window "$window" 1232 22 click 1;sleep 0.2
xdotool mousemove --window "$window" 1199 22 click 1;sleep 0.2
xdotool mousemove --window "$window" 23 460 click 1;sleep 0.2
xdotool key F2;sleep 0.5
capture preferences-changed
python3 - "$pref" <<'PY'
import json,sys
p=json.load(open(sys.argv[1]))
assert p["version"]==1 and p["dark"] is False and p["vi"] is False,p
assert p["show_grid"] is False and p["learn_open"] is True,p
PY
cp "$pref" "$out/preferences.json"
quit_clean
# Empty and relative XDG paths must both resolve to the same absolute HOME config.
export XDG_CONFIG_HOME="relative-should-not-be-used"
launch "$scratch/second" preferences-reopened
capture preferences-restarted
cmp "$pref" "$out/preferences.json"
test ! -e "$scratch/first/relative-should-not-be-used"
test ! -e "$scratch/second/relative-should-not-be-used"
# Stable header crop contains the actual translated mode labels and theme.
for name in before changed restarted; do
 convert "$out/preferences-$name.png" -crop 190x42+495+1 +repage "$scratch/$name-mode.png"
done
if compare -metric AE "$scratch/before-mode.png" "$scratch/changed-mode.png" null: 2>/dev/null; then echo "Theme/language controls did not visibly change";exit 1;fi
compare -metric AE "$scratch/changed-mode.png" "$scratch/restarted-mode.png" null: 2>/dev/null
# Learn dock is really restored, not merely recorded on disk.
convert "$out/preferences-changed.png" -crop 220x150+0+44 +repage "$scratch/changed-learn.png"
convert "$out/preferences-restarted.png" -crop 220x150+0+44 +repage "$scratch/restarted-learn.png"
compare -metric AE "$scratch/changed-learn.png" "$scratch/restarted-learn.png" null: 2>/dev/null
quit_clean
# One-off CLI overrides must not silently overwrite the user's saved selection.
launch "$scratch/first" preferences-override --dark --vi
capture preferences-override
quit_clean
cmp "$pref" "$out/preferences.json"
# Use the actual File menu checkbox (last row, after the four command groups).
# At the fixed native 1360x850 test size its label is at x80,y518.
launch "$scratch/first" preferences-reduced-motion-toggle
capture preferences-motion-before
xdotool mousemove --window "$window" 23 22 click 1
sleep 0.25
capture preferences-motion-menu-before
xdotool mousemove --window "$window" 80 518 click 1
sleep 0.35
python3 - "$pref" <<'PYTHON'
import json,sys
p=json.load(open(sys.argv[1]));assert p.get('reduce_motion') is True,p
PYTHON
capture preferences-motion-menu-after
xdotool key Escape;sleep 0.2
quit_clean
cp "$pref" "$scratch/calm.json"
launch "$scratch/second" preferences-reduced-motion
capture preferences-reduced-motion
# With reduced motion selected, the Save glyph's hover tone is immediate.
# The pure Tween test separately verifies zero duration, including reversal.
xdotool mousemove --window "$window" 404 22
sleep 0.06
import -window "$window" "$out/preferences-calm-hover-first.png"
sleep 0.18
import -window "$window" "$out/preferences-calm-hover-settled.png"
for frame in reduced-motion calm-hover-first calm-hover-settled; do
  convert "$out/preferences-$frame.png" -crop 30x30+389+7 +repage "$scratch/$frame-save.png"
done
compare -metric AE "$scratch/calm-hover-first-save.png" "$scratch/calm-hover-settled-save.png" null: 2>/dev/null
if compare -metric AE "$scratch/reduced-motion-save.png" "$scratch/calm-hover-settled-save.png" null: 2>/dev/null; then echo "Reduced motion removed hover feedback";exit 1;fi
xdotool mousemove --window "$window" 23 22 click 1
sleep 0.3
capture preferences-reduced-motion-menu
xdotool key Escape;sleep 0.2
quit_clean
cmp "$pref" "$scratch/calm.json"
echo "PASS: real theme/language + grid/Learn controls, graceful quit/restart from a different CWD, invalid XDG fallback, nonpersistent CLI overrides, and durable reduced motion."
