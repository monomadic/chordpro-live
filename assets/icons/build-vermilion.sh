#!/bin/bash
# Use Apple's native encodings for the small Finder representations.
set -euo pipefail
cd "$(dirname "$0")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
iconset="$work/vermilion.iconset"
mkdir "$iconset"
for size in 16 32 128 256 512; do
    base="$iconset/icon_${size}x${size}"
    sips -z "$size" "$size" vermilion.png --out "$base.png" >/dev/null
    sips -z "$((size * 2))" "$((size * 2))" vermilion.png --out "$base@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$work/vermilion.icns"
mv "$work/vermilion.icns" vermilion.icns
