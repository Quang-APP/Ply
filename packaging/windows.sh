#!/bin/sh
# Builds the Windows program and its installer from Linux: dist/ply-VERSION-windows-x86_64-setup.exe and -portable.zip
# Needs: mingw-w64, nsis, zip and: rustup target add x86_64-pc-windows-gnu
# Without rustup, PLY_WIN_RUSTC can name a compiler that has its library's source; the library is then built along.
# GitHub builds its own on real Windows, see packaging/build-release.yml.
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR=target/win
t=x86_64-pc-windows-gnu
if [ -n "${PLY_WIN_RUSTC:-}" ]; then
    export RUSTC=$PLY_WIN_RUSTC RUSTC_BOOTSTRAP=1
    cargo build --release --locked -Zbuild-std=std,panic_abort,panic_unwind -Zbuild-std-features= --target $t
else
    cargo build --release --locked --target $t
fi
v=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
exe=$PWD/target/win/$t/release/ply.exe
n="ply-$v-windows-x86_64"
d=$PWD/dist/$n-portable
rm -rf "$d" "$d.zip"; mkdir -p "$d/assets/fonts" "$d/assets/course/private-art"
cp README.md DESIGN.md RUNTIME.md THIRD_PARTY.md "$d/"
cp assets/fonts/OFL-Bricolage.txt "$d/assets/fonts/"
cp assets/course/Klea-LICENSE.md assets/course/Klea-ATTRIBUTION.txt "$d/assets/course/"
cp assets/course/private-art/*-LICENSE.txt assets/course/private-art/ATTRIBUTION.txt "$d/assets/course/private-art/"
makensis -V2 "-DEXE=$exe" "-DDOCS=$d" "-DOUT=$PWD/dist/$n-setup.exe" "-DVERSION=$v" packaging/windows/ply.nsi
cp "$exe" "$d/"
(cd "$d" && zip -qr9 "$d.zip" .)
ls -l "dist/$n-portable.zip" "dist/$n-setup.exe"
