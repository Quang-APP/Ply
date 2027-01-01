#!/usr/bin/env bash
# Verify the genuine importer from a clean project. Never mutate installed user assets.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
godot_bin=${GODOT_BIN:-godot}
command -v "$godot_bin" >/dev/null || { echo "Install Godot 4 or set GODOT_BIN." >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/project" "$work/home" "$work/cache"
tar -C "$here" --exclude=.godot --exclude=__pycache__ --exclude=.qa-cache --exclude=.qa-config --exclude=.qa-data --exclude='*.log' -cf - . | tar -C "$work/project" -xf -
# Regenerate the native portable fixtures with this checkout's Rust model and
# exporter, then import them in the disposable copy. Leave tracked fixtures unchanged.
if [ "${PLY_REGENERATE:-0}" = 1 ]; then
    root="$(cd "$here/.." && pwd)"
    fresh="$work/fresh"
    mkdir -p "$fresh"
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
    generate() {
        (cd "$root" && cargo run --locked --no-default-features --example "$1" -- "${@:2}")
    }
    generate export_demo "$fresh/core_export"
    generate export_advanced "$fresh/core_slots_v2"
    generate export_deform "$fresh/core_deform_v2"
    generate export_ik_v3 "$fresh/ik.ply" "$fresh/ik_v3"
    generate export_sway "$fresh/sway"
    generate export_mix "$fresh/mix_v3"
    generate export_clip_fixture "$fresh/clipping_v3"
    generate export_constraints "$root/assets/course/Lumen-MotionLab.ply" "$fresh/lumen_v3"
    generate export_constraints "$root/assets/course/Kelp-PathStudy.ply" "$fresh/kelp_v3"
    generate weighted_path_study "$fresh/weighted.ply"
    generate export_constraints "$fresh/weighted.ply" "$fresh/weighted_path_v3"
    for name in core_export core_slots_v2 core_deform_v2 ik_v3 mix_v3 clipping_v3 lumen_v3 kelp_v3 weighted_path_v3 sway; do
        rm -rf "$work/project/tests/fixtures/$name"
        cp -a "$fresh/$name" "$work/project/tests/fixtures/$name"
    done
fi
export HOME="$work/home" XDG_CACHE_HOME="$work/cache"
run() {
    local log="$1"; shift
    if command -v timeout >/dev/null; then
        timeout 120 "$godot_bin" --headless --path "$work/project" "$@" >"$work/$log" 2>&1 || { cat "$work/$log"; return 1; }
    else
        "$godot_bin" --headless --path "$work/project" "$@" >"$work/$log" 2>&1 || { cat "$work/$log"; return 1; }
    fi
    # Godot editor can return zero even when a resource import or script failed.
    if grep -Eq 'SCRIPT ERROR:|^ERROR:|Ply import:' "$work/$log"; then cat "$work/$log"; return 1; fi
    if [ "$log" != "import.log" ]; then cat "$work/$log"; fi
}
run import.log --editor --import --quit
run runtime.log --script res://tests/runtime_smoke.gd
run parity.log --script res://tests/core_parity.gd
run advanced.log --script res://tests/advanced_smoke.gd
run slots_v2.log --script res://tests/core_slots_v2.gd
run deform_v2.log --script res://tests/core_deform_v2.gd
run constraints_v3.log --script res://tests/core_constraints_v3.gd
run paths_v3.log --script res://tests/core_paths_v3.gd
run weighted_paths_v3.log --script res://tests/core_weighted_paths_v3.gd
run ik_v3.log --script res://tests/core_ik_v3.gd
run live_ik_v3.log --script res://tests/live_ik_v3.gd

run mix_v3.log --script res://tests/mix_v3.gd
run skin_components_v3.log --script res://tests/skin_components_v3.gd
run cross_v3.log --script res://tests/cross_v3.gd
run constraint_controls_v3.log --script res://tests/constraint_controls_v3.gd
run sway.log --script res://tests/sway.gd
run imported_v4.log --script res://tests/imported_v4.gd
run scene.log --quit-after 30
if [ "${PLY_PIXEL_QA:-0}" = 1 ]; then
    # Pixel readback needs an actual display (native window or Xvfb), not dummy headless rendering.
    if command -v timeout >/dev/null; then
        timeout 120 "$godot_bin" --audio-driver Dummy --path "$work/project" --script res://tests/advanced_pixels.gd >"$work/pixels.log" 2>&1 || { cat "$work/pixels.log"; exit 1; }
    else
        "$godot_bin" --audio-driver Dummy --path "$work/project" --script res://tests/advanced_pixels.gd >"$work/pixels.log" 2>&1 || { cat "$work/pixels.log"; exit 1; }
    fi
    if grep -Eq 'SCRIPT ERROR:|^ERROR:' "$work/pixels.log"; then cat "$work/pixels.log";exit 1;fi
    cat "$work/pixels.log"
    if command -v timeout >/dev/null; then
        timeout 120 "$godot_bin" --audio-driver Dummy --path "$work/project" --script res://tests/constraints_pixels.gd >"$work/constraints_pixels.log" 2>&1 || { cat "$work/constraints_pixels.log"; exit 1; }
    else
        "$godot_bin" --audio-driver Dummy --path "$work/project" --script res://tests/constraints_pixels.gd >"$work/constraints_pixels.log" 2>&1 || { cat "$work/constraints_pixels.log"; exit 1; }
    fi
    if grep -Eq 'SCRIPT ERROR:|^ERROR:' "$work/constraints_pixels.log"; then cat "$work/constraints_pixels.log"; exit 1;fi
    cat "$work/constraints_pixels.log"
    "$godot_bin" --audio-driver Dummy --path "$work/project" --script res://tests/cross_v3.gd >"$work/cross_pixels.log" 2>&1 || { cat "$work/cross_pixels.log"; exit 1; }
    if grep -Eq 'SCRIPT ERROR:|^ERROR:' "$work/cross_pixels.log"; then cat "$work/cross_pixels.log"; exit 1;fi
    cat "$work/cross_pixels.log"
fi
echo "PASS: clean Godot v1/v2/v3/v4 importer, runtime, Rust-export pose/slot/deform/path/IK parity and actual sample scene."
