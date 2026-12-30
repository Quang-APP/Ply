#!/bin/bash
set -euo pipefail
app="$(realpath "${1:-target/release/ply}")"
out="$(realpath -m "${2:-native-ui-qa}")"
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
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
  local scale=1 percent=100
  case "$name" in alignment-125-*) scale=1.25;percent=125;; alignment-200-*) scale=2;percent=200;; esac
  WINIT_X11_SCALE_FACTOR="$scale" "$app" "$lang" "$@" >"$out/$name.log" 2>&1 & pid=$!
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
  xdotool mousemove --window "$window" "$((w/2))" "$((h/4))"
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
  if [[ "$name" == artist-gallery-* ]]; then
    xdotool key ctrl+shift+o;sleep 0.5
    xdotool mousemove --window "$window" 35 45
    import -window "$window" "$out/$name-gallery.png"
    if cmp -s "$out/$name.png" "$out/$name-gallery.png";then echo "Artist gallery did not open";return 1;fi
    test "$(identify -format '%k' "$out/$name-gallery.png")" -gt 50
    # The single-sample row is centered at viewport center + 33 logical px;
    # measured independently in both full and compact eframe UI frames.
    local sample="$XDG_DATA_HOME/ply/artist-samples/Neutral Study.ply"
    local before_sha="$(sha256sum "$sample" | awk '{print $1}')"
    xdotool mousemove --window "$window" "$((w/2))" "$((h/2+33))" click 1
    for attempt in $(seq 1 60); do
      if xdotool getwindowname "$window" | grep -Fq 'Neutral Study';then break;fi
      sleep 0.1
    done
    xdotool getwindowname "$window" | grep -Fq 'Neutral Study'
    xdotool mousemove --window "$window" 35 45;sleep 0.5
    import -window "$window" "$out/$name-open.png"
    xdotool key space;sleep 0.24;xdotool key space;sleep 0.2
    import -window "$window" "$out/$name-pose.png"
    local canvas="$((w-320))x$((h-280))+60+60"
    convert "$out/$name-open.png" -crop "$canvas" +repage "$out/$name-before-canvas.png"
    convert "$out/$name-pose.png" -crop "$canvas" +repage "$out/$name-after-canvas.png"
    if compare -metric AE "$out/$name-before-canvas.png" "$out/$name-after-canvas.png" null: 2>/dev/null;then echo "Artist sample playback did not move artwork";return 1;fi
    test "$before_sha" = "$(sha256sum "$sample" | awk '{print $1}')"
    rm -f "$out/$name-before-canvas.png" "$out/$name-after-canvas.png"
    kill "$pid";wait "$pid" 2>/dev/null||:;pid="";return 0
  fi
  if [[ "$name" == overlap-events ]]; then
    local fixture="$home/overlap-events.ply"
    xdotool mousemove --window "$window" 635 22 click 1;sleep 0.3
    xdotool mousemove --window "$window" 778 730 click 1;sleep 0.35
    import -window "$window" "$out/$name-chooser.png"
    xdotool mousemove --window "$window" 850 662 click 1;sleep 0.25
    xdotool mousemove --window "$window" 680 85;sleep 0.25
    import -window "$window" "$out/$name-second-selected.png"
    xdotool mousemove --window "$window" 1200 138 click 1 key ctrl+a type "Second edited";sleep 0.3
    xdotool mousemove --window "$window" 1118 94 click 1;sleep 0.2;xdotool key ctrl+s;sleep 0.9
    python3 - "$fixture" <<'PYTHON'
import json,sys
ev=json.load(open(sys.argv[1]))["scene"]["animations"][0]["events"]
assert [e["name"] for e in ev]==["First marker","Second edited","Near marker"],ev
PYTHON
    cp "$fixture" "$home/overlap-before-delete.ply"
    xdotool mousemove --window "$window" 778 730 click 1;sleep 0.35
    xdotool mousemove --window "$window" 850 631 click 1;sleep 0.3
    xdotool mousemove --window "$window" 1151 247 click 1;sleep 0.4
    xdotool key ctrl+s;sleep 0.9
    python3 - "$home/overlap-before-delete.ply" "$fixture" <<'PYTHON'
import json,sys
before,after=(json.load(open(f)) for f in sys.argv[1:])
a,b=before["scene"],after["scene"]
assert [e["name"] for e in b["animations"][0]["events"]]==["Second edited","Near marker"]
assert a["bones"]==b["bones"] and a["slots"]==b["slots"] and a["animations"][0]["tracks"]==b["animations"][0]["tracks"]
print("PASS: native overlapping identical/near-time events individually renamed/deleted; rig and tracks unchanged")
PYTHON
    xdotool mousemove --window "$window" 680 85;sleep 0.3
    import -window "$window" "$out/$name-after-delete.png"
    kill "$pid";wait "$pid" 2>/dev/null||:;pid="";return 0
  fi
  # Real grouped Dope Sheet controls on sparse and dense licensed samples.
  if [[ "$name" == dope-* ]]; then
    xdotool mousemove --window "$window" 635 22 click 1;sleep 0.3
    xdotool mousemove --window "$window" 680 627 sleep 0.15 mousedown 1 sleep 0.20 mousemove --window "$window" 680 460 sleep 0.30 mouseup 1;sleep 0.4
    local height summary_y ruler_y toolbar_y
    height="$(python3 - "$XDG_CONFIG_HOME/ply/preferences.json" <<'PYTHON'
import json,sys
p=json.load(open(sys.argv[1]));h=p["timeline_h"]
assert h>320,(h,p)
print(round(h))
PYTHON
)"
    summary_y=$((850-height+76));ruler_y=$((summary_y-24));toolbar_y=$((850-height+21))
    xdotool mousemove --window "$window" 680 85;sleep 0.25
    import -window "$window" "$out/$name-overview.png"
    xdotool mousemove --window "$window" 19 "$((summary_y+48))" click 1 mousemove --window "$window" 680 85;sleep 0.3
    import -window "$window" "$out/$name-expanded.png"
    if cmp -s "$out/$name-overview.png" "$out/$name-expanded.png";then echo "Bone channel disclosure did not expand";return 1;fi
    xdotool mousemove --window "$window" 188 "$ruler_y" click 1;sleep 0.35
    import -window "$window" "$out/$name-filters.png"
    xdotool key Escape;sleep 0.25
    xdotool mousemove --window "$window" 204 "$((summary_y+55))" sleep 0.15 mousedown 1 sleep 0.20 mousemove --window "$window" 264 "$((summary_y+55))" sleep 0.30 mouseup 1;sleep 0.35
    python3 - "$XDG_CONFIG_HOME/ply/preferences.json" <<'PYTHON'
import json,sys
p=json.load(open(sys.argv[1]));assert 250<p["timeline_label_width"]<265,p
PYTHON
    xdotool mousemove --window "$window" 680 85;sleep 0.25
    import -window "$window" "$out/$name-width.png"
    xdotool mousemove --window "$window" 1264 832 click --repeat 2 1 mousemove --window "$window" 680 85;sleep 0.35
    import -window "$window" "$out/$name-zoom.png"
    xdotool mousemove --window "$window" 410 "$ruler_y" keydown Shift_L sleep 0.15 mousedown 1 sleep 0.20 mousemove --window "$window" 810 "$ruler_y" sleep 0.30 mouseup 1 keyup Shift_L
    xdotool mousemove --window "$window" 680 85;sleep 0.3
    import -window "$window" "$out/$name-loop-range.png"
    convert "$out/$name-zoom.png" -crop "780x23+280+$((ruler_y-11))" +repage "$home/$name-before-loop.png"
    convert "$out/$name-loop-range.png" -crop "780x23+280+$((ruler_y-11))" +repage "$home/$name-after-loop.png"
    if compare -metric AE "$home/$name-before-loop.png" "$home/$name-after-loop.png" null: 2>/dev/null;then echo "Preview loop range was not drawn";return 1;fi
    xdotool mousemove --window "$window" 711 "$toolbar_y" click 1 mousemove --window "$window" 680 85;sleep 0.3
    import -window "$window" "$out/$name-graph.png"
    if cmp -s "$out/$name-loop-range.png" "$out/$name-graph.png";then echo "Curve graph did not open";return 1;fi
    kill "$pid";wait "$pid" 2>/dev/null||:;pid="";return 0
  fi
  # Compact logical 820x560 at 100/125/200 percent actual X11 scale, both themes.
  # Verify disabled and enabled raster bounds rather than assuming DPI from a flag.
  if [[ "$name" == alignment-* ]]; then
    cp "$out/$name.png" "$out/$name-setup.png"
    python3 "$script_dir/check-transport-alignment.py" "$out/$name-setup.png" "$scale" 390.5 "$w" "$h"
    xdotool mousemove --window "$window" "$((558*percent/100))" "$((22*percent/100))" click 1 mousemove --window "$window" "$((w/2))" "$((h/4))"
    sleep 0.5
    import -window "$window" "$out/$name-animate.png"
    python3 "$script_dir/check-transport-alignment.py" "$out/$name-animate.png" "$scale" 390.5 "$w" "$h"
    if cmp -s "$out/$name-setup.png" "$out/$name-animate.png"; then echo "Animate mode did not switch";return 1;fi
    kill "$pid";wait "$pid" 2>/dev/null || :;pid=""
    return 0
  fi
  # Verify actual glyph pixels at fixed hit-target positions; no mockups. We
  # capture the same Loop states in both Setup/Animate and both themes.
  if [[ "$name" == contrast-* ]]; then
    local shot
    xdotool mousemove --window "$window" "$((w/2))" 85
    sleep 0.5
    import -window "$window" "$out/$name-setup-on.png"
    xdotool mousemove --window "$window" 443 651 click 1 mousemove --window "$window" "$((w/2))" 85
    sleep 0.5
    import -window "$window" "$out/$name-setup-off.png"
    # Disabled transport hover cannot alter its paint or baseline.
    xdotool mousemove --window "$window" 84 651;sleep 0.18
    import -window "$window" "$out/$name-play-disabled-hover.png"
    xdotool mousemove --window "$window" "$((w/2))" 85;sleep 0.2
    for frame in setup-off play-disabled-hover; do
      convert "$out/$name-$frame.png" -crop 24x24+72+639 +repage "$home/$name-$frame-play.png"
    done
    compare -metric AE "$home/$name-setup-off-play.png" "$home/$name-play-disabled-hover-play.png" null: 2>/dev/null
    # Capture actual temporary hover/press paint. The hit target, glyph anchor
    # and adjacent toolbar never reflow. A cancelled press restores the exact
    # settled Loop crop without changing the clip.
    xdotool mousemove --window "$window" 443 651
    import -window "$window" "$out/$name-hover-start.png"
    sleep 0.18
    import -window "$window" "$out/$name-hover-settled.png"
    xdotool mousedown 1
    sleep 0.08
    import -window "$window" "$out/$name-pressed.png"
    xdotool mousemove --window "$window" "$((w/2))" 85 mouseup 1
    sleep 0.25
    import -window "$window" "$out/$name-motion-rest.png"
    for frame in setup-off hover-settled pressed motion-rest; do
      convert "$out/$name-$frame.png" -crop 28x28+429+637 +repage "$home/$name-$frame-loop.png"
      convert "$out/$name-$frame.png" -crop 400x30+0+636 +repage "$home/$name-$frame-neighbors.png"
    done
    compare -metric AE "$home/$name-setup-off-loop.png" "$home/$name-motion-rest-loop.png" null: 2>/dev/null
    compare -metric AE "$home/$name-setup-off-neighbors.png" "$home/$name-motion-rest-neighbors.png" null: 2>/dev/null
    compare -metric AE "$home/$name-setup-off-neighbors.png" "$home/$name-hover-settled-neighbors.png" null: 2>/dev/null
    if compare -metric AE "$home/$name-setup-off-loop.png" "$home/$name-hover-settled-loop.png" null: 2>/dev/null; then echo "Hover feedback was not painted"; return 1; fi
    if compare -metric AE "$home/$name-hover-settled-loop.png" "$home/$name-pressed-loop.png" null: 2>/dev/null; then echo "Press feedback was not painted"; return 1; fi
    xdotool mousemove --window "$window" 635 22 click 1 mousemove --window "$window" "$((w/2))" 85
    sleep 0.5
    import -window "$window" "$out/$name-animate-off.png"
    xdotool mousemove --window "$window" 443 651 click 1 mousemove --window "$window" "$((w/2))" 85
    sleep 0.5
    import -window "$window" "$out/$name-animate-on.png"
    # Actual Play hover, press, canceled press, and playing Pause glyph, while
    # retaining the exact neighboring transport positions and hit widths.
    xdotool mousemove --window "$window" 84 651;sleep 0.18
    import -window "$window" "$out/$name-play-hover.png"
    xdotool mousedown 1;sleep 0.08
    import -window "$window" "$out/$name-play-pressed.png"
    xdotool mousemove --window "$window" "$((w/2))" 85 mouseup 1;sleep 0.25
    import -window "$window" "$out/$name-play-rest.png"
    for frame in animate-on play-hover play-pressed play-rest; do
      convert "$out/$name-$frame.png" -crop 28x28+70+637 +repage "$home/$name-$frame-transport-play.png"
      convert "$out/$name-$frame.png" -crop 66x30+0+636 +repage "$home/$name-$frame-transport-left.png"
      convert "$out/$name-$frame.png" -crop 62x30+101+636 +repage "$home/$name-$frame-transport-right.png"
    done
    for frame in play-hover play-pressed play-rest; do
      compare -metric AE "$home/$name-animate-on-transport-left.png" "$home/$name-$frame-transport-left.png" null: 2>/dev/null
      compare -metric AE "$home/$name-animate-on-transport-right.png" "$home/$name-$frame-transport-right.png" null: 2>/dev/null
    done
    compare -metric AE "$home/$name-animate-on-transport-play.png" "$home/$name-play-rest-transport-play.png" null: 2>/dev/null
    if compare -metric AE "$home/$name-animate-on-transport-play.png" "$home/$name-play-hover-transport-play.png" null: 2>/dev/null; then echo "Play hover unchanged";return 1;fi
    if compare -metric AE "$home/$name-play-hover-transport-play.png" "$home/$name-play-pressed-transport-play.png" null: 2>/dev/null; then echo "Play press unchanged";return 1;fi
    xdotool mousemove --window "$window" 84 651 click 1 mousemove --window "$window" "$((w/2))" 85;sleep 0.25
    import -window "$window" "$out/$name-pause-on.png"
    xdotool key space;sleep 0.2
    for frame in setup-on setup-off play-disabled-hover animate-on animate-off play-hover play-pressed play-rest pause-on; do
      python3 "$script_dir/check-transport-alignment.py" "$out/$name-$frame.png" 1 650.5 "$w" "$h"
    done
    python3 - "$out" "$name" <<'PYTHON'
import collections, pathlib, subprocess, sys
out,name=pathlib.Path(sys.argv[1]),sys.argv[2]
def lum(rgb):
    a=[v/255 for v in rgb]
    a=[v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4 for v in a]
    return sum(w*v for w,v in zip((.2126,.7152,.0722),a))
def contrast(a,b):
    x,y=sorted((lum(a),lum(b)))
    return (y+.05)/(x+.05)
def metrics(state,x,y):
    f=out/f'{name}-{state}.png'
    raw=subprocess.check_output(['convert',str(f),'-crop',f'20x20+{x-10}+{y-10}','+repage','-depth','8','rgb:-'])
    pixels=[tuple(raw[i:i+3]) for i in range(0,len(raw),3)]
    assert len(pixels)==400
    bg=collections.Counter(pixels).most_common(1)[0][0]
    ratios=sorted(contrast(p,bg) for p in pixels)
    return bg,sum(v>=3 for v in ratios),ratios[-8]
for mode in ('setup','animate'):
    on,off=(metrics(f'{mode}-{state}',443,651) for state in ('on','off'))
    assert on[1]>=8 and off[1]>=8,(name,mode,on,off)
    assert contrast(on[0],off[0])>=3,(name,mode,on,off)
    print(f'{name} {mode} Loop: on={on[1]} off={off[1]} pixels >=3:1')
# Play is genuinely unavailable in Setup. Confirm it becomes brighter and
# clearly visible in Animate, rather than raising disabled controls to active.
setup=metrics('setup-off',84,650);animate=metrics('animate-off',84,650)
assert animate[1]>=8 and animate[2]>setup[2],(name,setup,animate)
print(f'{name}: enabled Play={animate[1]} pixels >=3:1; Setup disabled={setup[1]}')
PYTHON
    # The other mixed-height row is the mixer header. Capture the actual
    # native surface after switching modes for independent visual review.
    xdotool key F3;sleep 0.5
    import -window "$window" "$out/$name-mixer.png"
    if cmp -s "$out/$name-animate-on.png" "$out/$name-mixer.png"; then echo "Mixer did not visibly open";return 1;fi
    kill "$pid"; wait "$pid" 2>/dev/null || :; pid=""
    return 0
  fi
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

capture contrast-dark --en 1360 850 --dark
capture contrast-light --en 1360 850 --light

capture alignment-100-dark --en 820 560 --dark
capture alignment-100-light --en 820 560 --light
capture alignment-125-dark --en 1025 700 --dark
capture alignment-125-light --en 1025 700 --light
capture alignment-200-dark --en 1640 1120 --dark
capture alignment-200-light --en 1640 1120 --light

capture dope-dark --en 1360 850 --dark
capture dope-dense-light --en 1360 850 --light "$(realpath assets/course/private-art/Owl.ply)"

python3 - "$home/overlap-events.ply" <<'PYTHON'
import json,sys
d=json.load(open("assets/course/Klea.ply"));d["name"]="Klea · event overlap QA"
d["scene"]["animations"][0]["events"]=[
 {"time":.4,"name":"First marker","value":"one"},
 {"time":.4,"name":"Second marker","value":"two"},
 {"time":.4000002,"name":"Near marker","value":"three"}]
json.dump(d,open(sys.argv[1],"w"),separators=(",",":"))
PYTHON
capture overlap-events --en 1360 850 --dark "$home/overlap-events.ply"

# Actual native v4 artist gallery at full and minimum supported window sizes.
mkdir -p "$XDG_DATA_HOME/ply/artist-samples"
python3 - "$XDG_DATA_HOME/ply/artist-samples/Neutral Study.ply" <<'PYFIXTURE'
import base64,json,sys,zlib,struct,binascii
def chunk(t,b):
 return struct.pack(">I",len(b))+t+b+struct.pack(">I",binascii.crc32(t+b)&0xffffffff)
png=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",1,1,8,6,0,0,0))+chunk(b"IDAT",zlib.compress(b"\0\x42\xb4\xc0\xff"))+chunk(b"IEND",b"")
scene={"schema":"ply.runtime","version":4,"canvas":{"width":128,"height":128},"bones":[{"id":"root","name":"Root","length":0}],"slots":[{"id":"slot","name":"Tile","bone":"root","attachment":"part"}],"attachments":[{"id":"part","name":"Tile","slot":"slot","texture":"textures/tile.png","width":1,"height":1,"transform":{"x":32,"y":32,"scale_x":64,"scale_y":64}}],"animations":[{"id":"arc","name":"Arc","duration":1,"tracks":[{"bone":"root","property":"y","keys":[{"time":0,"value":0},{"time":0.5,"value":16},{"time":1,"value":0}]}]}],"imported_rig":{"inherit":{},"ik":[]}}
doc={"schema":"ply.project","version":4,"name":"Neutral Study","scene":scene,"textures":{"textures/tile.png":{"width":1,"height":1,"png":base64.b64encode(png).decode()}},"notices":{"LICENSE.txt":"Original neutral test fixture."},"next_id":1}
json.dump(doc,open(sys.argv[1],"w"))
PYFIXTURE
capture artist-gallery-en --en 1360 850 --dark
capture artist-gallery-vi --vi 820 560 --light
