#!/usr/bin/env bash
set -euo pipefail
manifest="$(dirname "$(readlink -f "$0")")/../crates/app/Cargo.toml"
current=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$manifest" | head -n1)
base=${current%%-*}
IFS=. read -r major minor build <<<"$base"
mode=${1:-build}
if [[ $current == *-* && $mode != beta && $mode != release ]]; then
    echo "$current is a beta: use '$0 beta' for the next one or '$0 release' to ship it" >&2
    exit 2
fi
case "$mode" in
    build) next="$major.$minor.$((build + 1))" ;;
    minor) next="$major.$((minor + 1)).0" ;;
    beta)
        if [[ $current == *-beta.* ]]; then
            next="$base-beta.$(( ${current##*-beta.} + 1 ))"
        else
            next="$major.$((minor + 1)).0-beta.1"
        fi
        ;;
    release) next="$base" ;;
    *) echo "usage: $0 [build|minor|beta|release]" >&2; exit 2 ;;
esac
sed -i "0,/^version = \"$current\"$/s//version = \"$next\"/" "$manifest"
echo "$next"
