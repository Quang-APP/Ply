#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)
test -n "$version"
name="ply-$version-linux-x86_64"
binary="${CARGO_TARGET_DIR:-target}/release/ply"
test -x "$binary"
mkdir -p "dist/$name"
install -m 755 "$binary" "dist/$name/ply"
install -m 755 packaging/install.sh packaging/uninstall.sh "dist/$name/"
install -m 644 packaging/ply.svg packaging/ply-128.png "dist/$name/"
for doc in README.md DESIGN.md RUNTIME.md THIRD_PARTY.md LICENSE; do
  if [ -f "$doc" ]; then install -m 644 "$doc" "dist/$name/"; fi
done
install -d "dist/$name/assets/fonts" "dist/$name/assets/licenses"
install -m 644 assets/fonts/OFL-Bricolage.txt "dist/$name/assets/fonts/"
install -m 644 assets/licenses/LUCIDE.txt "dist/$name/assets/licenses/"
if [ -f assets/course/Klea.ply ]; then
  install -d "dist/$name/assets/course"
  install -m 644 assets/course/Klea-LICENSE.md assets/course/Klea-ATTRIBUTION.txt "dist/$name/assets/course/"
fi
if [ -d assets/course/private-art ]; then
  install -d "dist/$name/assets/course/private-art"
  install -m 644 assets/course/private-art/Alien-LICENSE.txt assets/course/private-art/Owl-LICENSE.txt assets/course/private-art/Speedy-LICENSE.txt assets/course/private-art/Goblins-LICENSE.txt assets/course/private-art/Mix-and-match-LICENSE.txt assets/course/private-art/Windmill-LICENSE.txt assets/course/private-art/Vine-LICENSE.txt assets/course/private-art/Coin-LICENSE.txt assets/course/private-art/ATTRIBUTION.txt "dist/$name/assets/course/private-art/"
fi
tar -czf "dist/$name.tar.gz" -C dist "$name"
