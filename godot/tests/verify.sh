#!/usr/bin/env bash
# Verify the genuine importer from a clean project. Never mutate installed user assets.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
godot_bin=${GODOT_BIN:-godot}
command -v "$godot_bin" >/dev/null || { echo "Install Godot 4 or set GODOT_BIN." >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/project" "$work/home" "$work/cache"
tar -C "$here" --exclude=.godot --exclude=__pycache__ --exclude='*.log' -cf - . | tar -C "$work/project" -xf -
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
run scene.log --quit-after 30
echo "PASS: clean Godot importer, runtime, Rust-export pose parity and actual sample scene."
