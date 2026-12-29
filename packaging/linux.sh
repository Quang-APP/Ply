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
install -m 644 packaging/ply.svg "dist/$name/"
for doc in README.md DESIGN.md RUNTIME.md THIRD_PARTY.md LICENSE; do
  if [ -f "$doc" ]; then install -m 644 "$doc" "dist/$name/"; fi
done
install -d "dist/$name/assets/fonts" "dist/$name/assets/licenses"
install -m 644 assets/fonts/OFL-Bricolage.txt "dist/$name/assets/fonts/"
install -m 644 assets/licenses/LUCIDE.txt "dist/$name/assets/licenses/"
tar -czf "dist/$name.tar.gz" -C dist "$name"
