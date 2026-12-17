#!/usr/bin/env bash
set -euo pipefail
here=$(dirname "$(readlink -f "$0")")
desktop=$(readlink -f "$here/..")
target=x86_64-pc-windows-msvc
release="$desktop/target/$target/release"
exe=${PORTABLE_EXE:-$release/PALTO.exe}
dlls=${PORTABLE_DLLS:-$desktop/crates/app/windows/ffmpeg}
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$desktop/crates/app/Cargo.toml" | head -n1)
out=${PORTABLE_OUT:-$release/bundle/portable}

[ -f "$exe" ] || { echo "Missing $exe: run tools/build-windows.sh first." >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
folder="$work/PALTO"
mkdir -p "$folder" "$out"
cp "$exe" "$folder/PALTO.exe"
cp "$dlls"/*.dll "$folder/"
: >"$folder/portable.txt"
cat >"$folder/READ ME.txt" <<'TEXT'
PALTO portable

Run PALTO.exe from this folder. Everything PALTO saves (songs, services, media, Bibles, settings and backups) goes into the PALTO-data folder next to PALTO.exe, so copying or moving this whole folder, for example to a USB stick, takes your library with it.

Delete portable.txt to make PALTO use the normal Windows user folder again.

This copy does not update itself. To update, download the newest portable zip and unpack it over this folder: PALTO-data is not in the zip, so your data stays.

Windows 10 and 11 already include the WebView2 runtime that PALTO needs.
TEXT
zip="$out/PALTO_${version}_portable.zip"
rm -f "$zip"
python3 - "$work" "$zip" <<'PY'
import os, sys, zipfile
root, target = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
    for folder, _, files in os.walk(root):
        for name in sorted(files):
            path = os.path.join(folder, name)
            archive.write(path, os.path.relpath(path, root))
PY
echo "$zip"
