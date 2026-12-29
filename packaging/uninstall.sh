#!/bin/sh
set -eu
data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/ply" "$data_dir/applications/io.github.quangapp.Ply.desktop" "$data_dir/icons/hicolor/scalable/apps/io.github.quangapp.Ply.svg"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$data_dir/applications" || :
printf 'Ply removed. Your projects and preferences are untouched.\n'
