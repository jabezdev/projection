#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$(readlink -f "$0")")
desktop=$(readlink -f "$here/..")
[ "$(uname -s)" = Darwin ] || { echo "Run this on a Mac." >&2; exit 1; }
command -v brew >/dev/null || { echo "Install Homebrew first: https://brew.sh" >&2; exit 1; }
command -v bun >/dev/null || { echo "Install Bun first: https://bun.sh" >&2; exit 1; }
for formula in ffmpeg dylibbundler pkgconf; do
    brew list "$formula" >/dev/null 2>&1 || brew install "$formula"
done
arch=$(uname -m)
[ "$arch" = arm64 ] && target=aarch64-apple-darwin || target=x86_64-apple-darwin
rustup target add "$target" >/dev/null

cd "$desktop/crates/app"
bun install --frozen-lockfile
bun install --frozen-lockfile --cwd frontend
bunx tauri build --target "$target" --bundles app

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
app="$desktop/target/$target/release/bundle/macos/PALTO.app"
dylibbundler -od -b -x "$app/Contents/MacOS/PALTO" -d "$app/Contents/Frameworks" -p @executable_path/../Frameworks/
codesign --force --deep --sign - "$app"
out="$desktop/target/$target/release/bundle/dmg"
mkdir -p "$out"
hdiutil create -volname PALTO -srcfolder "$app" -ov -format UDZO "$out/PALTO_${version}_${arch}.dmg"
echo "Built $out/PALTO_${version}_${arch}.dmg (ad-hoc signed: open it with right-click, Open the first time)"
