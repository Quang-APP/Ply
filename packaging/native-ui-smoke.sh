#!/bin/bash
set -euo pipefail
app="$(realpath "${1:-target/release/ply}")"
out="$(realpath -m "${2:-native-ui-qa}")"
mkdir -p "$out"
home="$(mktemp -d)"
export XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" XDG_CACHE_HOME="$home/cache"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME"
export LIBGL_ALWAYS_SOFTWARE=1 LP_NUM_THREADS=2
pid=""
cleanup(){ if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || :; wait "$pid" 2>/dev/null || :; fi; rm -rf "$home"; }
trap cleanup EXIT
capture(){
  local name="$1" lang="$2" w="$3" h="$4"; shift 4
  # Independent screenshot profiles: persistent Learn visibility must not leak across fixtures.
  export XDG_CONFIG_HOME="$home/config/$name"
  mkdir -p "$XDG_CONFIG_HOME"
  "$app" "$lang" "$@" >"$out/$name.log" 2>&1 & pid=$!
  local window=""
  for attempt in $(seq 1 100); do
    if ! kill -0 "$pid" 2>/dev/null; then cat "$out/$name.log"; return 1; fi
    window="$(xdotool search --onlyvisible --name 'Ply$' 2>/dev/null | head -n1 || :)"
    if [ -n "$window" ]; then break; fi
    sleep 0.15
  done
  test -n "$window"
  xdotool windowsize "$window" "$w" "$h"
  xdotool windowfocus "$window"
  sleep 3
  # X11 must advertise the desktop ID and the embedded 128px icon.
  xprop -id "$window" WM_CLASS _NET_WM_ICON >"$out/$name-window-properties.txt"
  grep -F '"io.github.quangapp.Ply"' "$out/$name-window-properties.txt"
  grep -Eq 'Icon [(]128 x 128[)]' "$out/$name-window-properties.txt"
  # Background preview decode may need a few frames on the software renderer.
  # Verify settled pixels (not a mock-up or an unpainted frame).
  for attempt in $(seq 1 12); do
    import -window "$window" "$out/$name.png"
    sleep 0.15
    import -window "$window" "$out/$name-settling.png"
    if compare -metric AE "$out/$name.png" "$out/$name-settling.png" null: 2>/dev/null; then break; fi
  done
  rm -f "$out/$name-settling.png"
  # Reject an unpainted/blank window. Store actual frame for human visual review.
  test "$(identify -format '%k' "$out/$name.png")" -gt 50
  # The compact zoom buttons are visible on the native timeline footer.
  if [ "$name" = default-en ]; then
    xdotool mousemove --window "$window" "$((w-99))" "$((h-18))" click 1
    xdotool mousemove --window "$window" "$((w/2))" 85
    sleep 0.3
    import -window "$window" "$out/$name-zoom.png"
    # A zoom button must actually change the ruler, not merely its hover state.
    local crop="$((w-220))x80+210+$((h-170))"
    convert "$out/$name.png" -crop "$crop" +repage "$out/$name-ruler-before.png"
    convert "$out/$name-zoom.png" -crop "$crop" +repage "$out/$name-ruler-zoom.png"
    if compare -metric AE "$out/$name-ruler-before.png" "$out/$name-ruler-zoom.png" null: 2>/dev/null; then echo "Timeline zoom did not change the ruler"; return 1; fi
    xdotool mousemove --window "$window" "$((w*48/100))" "$((h-18))" mousedown 1
    sleep 0.12
    xdotool mousemove --window "$window" "$((w*64/100))" "$((h-18))"
    sleep 0.2
    xdotool mouseup 1 mousemove --window "$window" "$((w/2))" 85
    sleep 0.3
    import -window "$window" "$out/$name-range.png"
    convert "$out/$name-range.png" -crop "$crop" +repage "$out/$name-ruler-range.png"
    if compare -metric AE "$out/$name-ruler-zoom.png" "$out/$name-ruler-range.png" null: 2>/dev/null; then echo "Timeline range drag did not pan the ruler"; return 1; fi
    rm -f "$out/$name-ruler-before.png" "$out/$name-ruler-zoom.png" "$out/$name-ruler-range.png"
    # Fit returns the view to the full timeline before Learn screenshots.
    xdotool mousemove --window "$window" "$((w-75))" "$((h-18))" click 1
    xdotool mousemove --window "$window" "$((w/2))" 85
  fi
  xdotool key F2
  sleep 0.7
  import -window "$window" "$out/$name-learn.png"
  test "$(identify -format '%k' "$out/$name-learn.png")" -gt 50
  if cmp -s "$out/$name.png" "$out/$name-learn.png"; then echo "Learn did not visibly open"; return 1; fi
  kill "$pid"; wait "$pid" 2>/dev/null || :; pid=""
}
capture default-en --en 1360 850
capture default-vi --vi 820 560
capture outfits-en --en 1360 850 "$(realpath assets/course/private-art/Mix-and-match.ply)"
