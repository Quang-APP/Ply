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
for doc in README.md DESIGN.md LICENSE; do
  if [ -f "$doc" ]; then install -m 644 "$doc" "dist/$name/"; fi
done
tar -czf "dist/$name.tar.gz" -C dist "$name"
