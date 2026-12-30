#!/bin/sh
set -eu
data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/ply" "$data_dir/applications/io.github.quangapp.Ply.desktop" "$data_dir/icons/hicolor/scalable/apps/io.github.quangapp.Ply.svg" "$data_dir/icons/hicolor/128x128/apps/io.github.quangapp.Ply.png"
doc_dir="$data_dir/ply"
for doc in README.md DESIGN.md RUNTIME.md THIRD_PARTY.md LICENSE; do rm -f "$doc_dir/$doc"; done
rm -f "$doc_dir/assets/fonts/OFL-Bricolage.txt" "$doc_dir/assets/licenses/LUCIDE.txt"
rm -f "$doc_dir/assets/course/Klea-LICENSE.md" "$doc_dir/assets/course/Klea-ATTRIBUTION.txt"
rm -f "$doc_dir/assets/course/private-art/Alien-LICENSE.txt" "$doc_dir/assets/course/private-art/Owl-LICENSE.txt" "$doc_dir/assets/course/private-art/Speedy-LICENSE.txt" "$doc_dir/assets/course/private-art/Goblins-LICENSE.txt" "$doc_dir/assets/course/private-art/Mix-and-match-LICENSE.txt" "$doc_dir/assets/course/private-art/Windmill-LICENSE.txt" "$doc_dir/assets/course/private-art/Vine-LICENSE.txt" "$doc_dir/assets/course/private-art/Coin-LICENSE.txt" "$doc_dir/assets/course/private-art/ATTRIBUTION.txt"
rmdir "$doc_dir/assets/course/private-art" 2>/dev/null || :
rmdir "$doc_dir/assets/course" 2>/dev/null || :
rmdir "$doc_dir/assets/fonts" "$doc_dir/assets/licenses" "$doc_dir/assets" "$doc_dir" 2>/dev/null || :
if [ -d "$data_dir/icons/hicolor" ]; then
    command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$data_dir/icons/hicolor" >/dev/null 2>&1 || :
fi
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$data_dir/applications" || :
printf 'Ply removed. Your projects and preferences are untouched.\n'
