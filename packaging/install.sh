#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
bin_dir="$HOME/.local/bin"
data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"
install -d "$bin_dir" "$data_dir/applications" "$data_dir/icons/hicolor/scalable/apps" "$data_dir/icons/hicolor/128x128/apps"
tmp=$(mktemp "$bin_dir/.ply.XXXXXX")
trap 'rm -f "$tmp"' EXIT HUP INT TERM
install -m 755 "$here/ply" "$tmp"
mv -f "$tmp" "$bin_dir/ply"
install -m 644 "$here/ply.svg" "$data_dir/icons/hicolor/scalable/apps/io.github.quangapp.Ply.svg"
install -m 644 "$here/ply-128.png" "$data_dir/icons/hicolor/128x128/apps/io.github.quangapp.Ply.png"
doc_dir="$data_dir/ply"
install -d "$doc_dir/assets/fonts" "$doc_dir/assets/licenses"
for doc in README.md DESIGN.md RUNTIME.md THIRD_PARTY.md LICENSE; do
    [ ! -f "$here/$doc" ] || install -m 644 "$here/$doc" "$doc_dir/"
done
install -m 644 "$here/assets/fonts/OFL-Bricolage.txt" "$doc_dir/assets/fonts/"
install -m 644 "$here/assets/licenses/LUCIDE.txt" "$doc_dir/assets/licenses/"
if [ -d "$here/assets/course" ]; then
    install -d "$doc_dir/assets/course"
    install -m 644 "$here/assets/course/Klea-LICENSE.md" "$here/assets/course/Klea-ATTRIBUTION.txt" "$doc_dir/assets/course/"
fi
if [ -d "$here/assets/course/private-art" ]; then
    install -d "$doc_dir/assets/course/private-art"
    install -m 644 "$here/assets/course/private-art/Alien-LICENSE.txt" "$here/assets/course/private-art/Owl-LICENSE.txt" "$here/assets/course/private-art/Speedy-LICENSE.txt" "$here/assets/course/private-art/Goblins-LICENSE.txt" "$here/assets/course/private-art/Mix-and-match-LICENSE.txt" "$here/assets/course/private-art/Windmill-LICENSE.txt" "$here/assets/course/private-art/Vine-LICENSE.txt" "$here/assets/course/private-art/Coin-LICENSE.txt" "$here/assets/course/private-art/ATTRIBUTION.txt" "$doc_dir/assets/course/private-art/"
fi
# Desktop Exec quoting follows the freedesktop specification.
exec_path=$(printf '%s' "$bin_dir/ply" | sed 's/[\\`"$]/\\&/g; s/%/%%/g')
desktop=$(mktemp "$data_dir/applications/.ply.XXXXXX")
trap 'rm -f "$tmp" "$desktop"' EXIT HUP INT TERM
cat > "$desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Ply
Comment=2D skeletal animation
Exec="$exec_path" %f
Icon=io.github.quangapp.Ply
Terminal=false
Categories=Graphics;2DGraphics;
StartupNotify=true
StartupWMClass=io.github.quangapp.Ply
DESKTOP
chmod 644 "$desktop"
mv -f "$desktop" "$data_dir/applications/io.github.quangapp.Ply.desktop"
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$data_dir/icons/hicolor" >/dev/null 2>&1 || :
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$data_dir/applications" || :
printf 'Ply installed. Open it from your application menu.\n'
